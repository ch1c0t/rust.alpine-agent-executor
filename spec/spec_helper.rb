require "base64"
require "fileutils"
require "json"
require "open3"
require "pty"
require "io/console"
require "tmpdir"
require "timeout"
require "rspec"

ROOT = File.expand_path("..", __dir__)
BINARY = ENV.fetch(
  "ALPINE_AGENT_EXECUTOR",
  File.join(ROOT, "target", "debug", "alpine-agent-executor")
)

RSpec.configure do |config|
  config.before(:suite) do
    unless ENV.key?("ALPINE_AGENT_EXECUTOR")
      _stdout, stderr, status = Open3.capture3(
        "cargo", "build", "--manifest-path",
        File.join(ROOT, "Cargo.toml"),
        chdir: ROOT
      )
      raise "cargo build failed:\n#{stderr}" unless status.success?
    end
    unless File.executable?(BINARY)
      raise "executor is not executable: #{BINARY}"
    end
  end
end

module ExecutorHarness
  def with_executor
    Dir.mktmpdir("alpine-agent-executor") do |directory|
      @directory = directory
      @sysfs = File.join(directory, "sysfs")
      @dev = File.join(directory, "dev")
      @audit = File.join(directory, "audit.jsonl")
      @runs = File.join(directory, "runs")
      FileUtils.mkdir_p(@sysfs)
      FileUtils.mkdir_p(@dev)
      @stdin, @stdout, @stderr, @wait = Open3.popen3(
        BINARY,
        "--sysfs-root", @sysfs,
        "--dev-root", @dev,
        "--audit-log", @audit,
        "--runs-dir", @runs,
        "--scan-interval-ms", "30"
      )
      yield
    ensure
      @stdin&.close rescue nil
      @stdout&.close rescue nil
      @stderr&.close rescue nil
      if @wait&.alive?
        Process.kill("TERM", @wait.pid)
        @wait.join(2)
      end
    end
  end

  def plug_port(name: "org.alpine.agent.exec.0", entry: "vport0p1")
    master, slave = PTY.open
    slave.raw!
    FileUtils.mkdir_p(File.join(@sysfs, entry))
    File.write(File.join(@sysfs, entry, "name"), "#{name}\n")
    File.symlink(slave.path, File.join(@dev, entry))
    [master, slave, entry]
  end

  def unplug_port(master, slave, entry)
    FileUtils.rm_f(File.join(@sysfs, entry, "name"))
    FileUtils.rm_rf(File.join(@sysfs, entry))
    FileUtils.rm_f(File.join(@dev, entry))
    master.close unless master.closed?
    slave.close unless slave.closed?
  end

  def send_request(master, request)
    master.write(JSON.generate(request) + "\n")
  end

  def read_event(master, timeout: 4)
    Timeout.timeout(timeout) do
      loop do
        line = master.gets
        raise "virtio stream closed" unless line
        return JSON.parse(line)
      end
    end
  end

  def run_request(master, id:, executable:, args: [], timeout_ms: 3000)
    send_request(master, {
      protocol: 1,
      request_id: id,
      executable: executable,
      args: args,
      timeout_ms: timeout_ms
    })
    events = []
    loop do
      event = read_event(master)
      events << event
      break if event["type"] == "command_finished"
    end
    events
  end

  def audit_events
    return [] unless File.exist?(@audit)
    File.readlines(@audit).map { |line| JSON.parse(line) }
  end
end
