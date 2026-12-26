require_relative "../../spec_helper"

RSpec.describe "virtio-serial interruption" do
  include ExecutorHarness

  it "kills a running command and accepts a replacement" do
    with_executor do
      first = plug_ready_port(entry: "vport1p1")
      marker = File.join(@directory, "command-finished")
      command = "sleep 0.5; echo finished > #{marker}"
      send_request(first.first, {
        protocol: 1, request_id: "interrupted-001",
        executable: "/bin/sh", args: ["-c", command],
        timeout_ms: 5000
      })
      expect(read_event(first.first)).to include(
        "type" => "command_started",
        "request_id" => "interrupted-001"
      )
      unplug_port(*first)
      expect { audit_events }.to eventually(
        record_event("process_interrupted",
          request_id: "interrupted-001"), timeout: 3
      )
      sleep 0.6
      expect(File).not_to exist(marker)
      with_connected_port(entry: "vport3p1") do |master|
        events = run_request(
          master, id: "after-unplug-001",
          executable: "/bin/echo", args: ["reconnected"]
        )
        expect(events).to finish_with(exit_code: 0)
      end
    end
  end
end
