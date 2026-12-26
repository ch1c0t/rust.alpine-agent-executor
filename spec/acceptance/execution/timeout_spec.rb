require_relative "../../spec_helper"

RSpec.describe "command timeout" do
  include ExecutorHarness

  it "terminates a command after its deadline" do
    with_executor do
      with_connected_port do |master|
        events = run_request(
          master, id: "timeout-001", executable: "/bin/sleep",
          args: ["5"], timeout_ms: 100
        )
        expect(events).to finish_with(
          exit_code: 124, timed_out: true,
          request_id: "timeout-001"
        )
        expect(audit_events).to record_audit_sequence(
          "command_accepted", "process_started",
          "process_timed_out", "command_finished",
          request_id: "timeout-001"
        )
      end
    end
  end
end
