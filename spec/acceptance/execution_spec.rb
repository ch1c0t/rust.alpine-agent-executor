require_relative "../spec_helper"

RSpec.describe "virtio-serial command execution" do
  include ExecutorHarness

  it "executes an absolute executable and returns streamed output and hashes" do
    with_executor do
      master, slave, entry = plug_port
      sleep 0.1
      events = run_request(
        master,
        id: "hello-001",
        executable: "/bin/echo",
        args: ["hello", "guest"]
      )

      output = events.select { |event| event["type"] == "output" }
      finished = events.last
      expect(output.map { |event| event["stream"] }).to include("stdout")
      expect(Base64.decode64(output.find { |event| event["stream"] == "stdout" }["data_base64"]))
        .to eq("hello guest\n")
      expect(finished["type"]).to eq("command_finished")
      expect(finished["exit_code"]).to eq(0)
      expect(finished["stdout_sha256"]).to match(/\A[0-9a-f]{64}\z/)
      expect(audit_events.map { |event| event["event"] })
        .to include("command_accepted", "process_started", "command_finished")
      unplug_port(master, slave, entry)
    end
  end

  it "does not interpret shell metacharacters" do
    with_executor do
      master, slave, entry = plug_port
      sleep 0.1
      marker = File.join(@directory, "not-a-command")
      events = run_request(
        master,
        id: "literal-001",
        executable: "/usr/bin/printf",
        args: ["%s", "; touch #{marker}"]
      )
      stdout = events.select { |event| event["type"] == "output" }
        .map { |event| Base64.decode64(event["data_base64"]) }.join
      expect(stdout).to eq("; touch #{marker}")
      expect(File).not_to exist(marker)
      unplug_port(master, slave, entry)
    end
  end

  it "rejects invalid protocol versions" do
    with_executor do
      master, slave, entry = plug_port
      sleep 0.1
      send_request(master, {
        protocol: 99,
        request_id: "bad-version",
        executable: "/bin/true"
      })
      event = read_event(master)
      expect(event["type"]).to eq("request_rejected")
      expect(event["detail"]).to include("unsupported protocol version")
      unplug_port(master, slave, entry)
    end
  end

  it "rejects relative executable paths" do
    with_executor do
      master, slave, entry = plug_port
      sleep 0.1
      send_request(master, {
        protocol: 1,
        request_id: "relative-path",
        executable: "echo"
      })
      event = read_event(master)
      expect(event["type"]).to eq("request_rejected")
      expect(event["detail"]).to include("absolute")
      unplug_port(master, slave, entry)
    end
  end


  it "rejects loader and PATH environment overrides" do
    with_executor do
      master, slave, entry = plug_port
      sleep 0.1
      send_request(master, {
        protocol: 1,
        request_id: "unsafe-env",
        executable: "/bin/true",
        env: {"LD_PRELOAD" => "/tmp/inject.so"}
      })
      event = read_event(master)
      expect(event["type"]).to eq("request_rejected")
      expect(event["detail"]).to include("environment")
      unplug_port(master, slave, entry)
    end
  end

  it "terminates a command on timeout" do
    with_executor do
      master, slave, entry = plug_port
      sleep 0.1
      events = run_request(
        master,
        id: "timeout-001",
        executable: "/bin/sleep",
        args: ["5"],
        timeout_ms: 100
      )
      finished = events.last
      expect(finished["exit_code"]).to eq(124)
      expect(finished["timed_out"]).to eq(true)
      expect(audit_events.map { |event| event["event"] })
        .to include("process_timed_out")
      unplug_port(master, slave, entry)
    end
  end
end
