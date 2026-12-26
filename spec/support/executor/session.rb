module ExecutorSession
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
        BINARY, "--sysfs-root", @sysfs,
        "--dev-root", @dev, "--audit-log", @audit,
        "--runs-dir", @runs, "--scan-interval-ms", "30"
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
end
