require_relative "../../spec_helper"

RSpec.describe "virtio-serial reconnection" do
  include ExecutorHarness

  it "rediscovers a replacement vport node" do
    with_executor do
      first = plug_ready_port(entry: "vport0p1")
      events = run_request(
        first.first, id: "hotplug-001", executable: "/bin/echo",
        args: ["first"]
      )
      expect(events).to finish_with(exit_code: 0)
      unplug_port(*first)
      expect { audit_events }.to eventually(
        record_event("device_disconnected"), timeout: 3
      )
      with_connected_port(entry: "vport4p1") do |master|
        events = run_request(
          master, id: "hotplug-002", executable: "/bin/echo",
          args: ["second"]
        )
        expect(events).to finish_with(exit_code: 0)
      end
      expect(audit_events).to record_audit_sequence(
        "device_connected", "device_disconnected",
        "device_connected"
      )
    end
  end
end
