require_relative "../spec_helper"

RSpec.describe "virtio-serial hotplug lifecycle" do
  include ExecutorHarness

  it "waits for a device, rediscovers a different vport node, and resumes" do
    with_executor do
      sleep 0.15
      master1, slave1, entry1 = plug_port(entry: "vport0p1")
      sleep 0.1
      first = run_request(
        master1,
        id: "hotplug-001",
        executable: "/bin/echo",
        args: ["first"]
      )
      expect(first.last["exit_code"]).to eq(0)

      unplug_port(master1, slave1, entry1)
      sleep 0.15

      master2, slave2, entry2 = plug_port(entry: "vport4p1")
      second = run_request(
        master2,
        id: "hotplug-002",
        executable: "/bin/echo",
        args: ["second"]
      )
      expect(second.last["exit_code"]).to eq(0)
      expect(audit_events.map { |event| event["event"] })
        .to include("device_connected", "device_disconnected")

      unplug_port(master2, slave2, entry2)
    end
  end

  it "kills an active process after unplug and accepts a replacement port" do
    with_executor do
      master1, slave1, entry1 = plug_port(entry: "vport1p1")
      sleep 0.1

      child_pid_file = File.join(@directory, "child.pid")
      shell_command = "sleep 10 & echo $! > #{child_pid_file}; wait"
      send_request(master1, {
        protocol: 1,
        request_id: "interrupted-001",
        executable: "/bin/sh",
        args: ["-c", shell_command],
        timeout_ms: 15000
      })
      started = read_event(master1)
      expect(started["type"]).to eq("command_started")
      Timeout.timeout(2) do
        sleep 0.02 until File.exist?(child_pid_file)
      end
      child_pid = File.read(child_pid_file).to_i
      expect(Process.kill(0, child_pid)).to eq(1)

      unplug_port(master1, slave1, entry1)
      Timeout.timeout(2) do
        loop do
          begin
            Process.kill(0, child_pid)
            sleep 0.02
          rescue Errno::ESRCH
            break
          end
        end
      end

      master2, slave2, entry2 = plug_port(entry: "vport3p1")
      events = run_request(
        master2,
        id: "after-unplug-001",
        executable: "/bin/echo",
        args: ["reconnected"]
      )
      expect(events.last["exit_code"]).to eq(0)
      expect(audit_events.map { |event| event["event"] })
        .to include("process_interrupted")
      unplug_port(master2, slave2, entry2)
    end
  end
end
