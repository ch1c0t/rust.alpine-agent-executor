require_relative "../../spec_helper"

RSpec.describe "command output" do
  include ExecutorHarness

  it "streams output and records completion" do
    with_executor do
      with_connected_port do |master|
        events = run_request(
          master, id: "hello-001", executable: "/bin/echo",
          args: ["hello", "guest"]
        )
        expect(events).to emit_output(
          stream: "stdout", data: "hello guest\n",
          request_id: "hello-001"
        )
        expect(events).to finish_with(
          exit_code: 0, timed_out: false, request_id: "hello-001"
        )
        finished = events.find { |event|
          event["type"] == "command_finished"
        }
        expect(finished["stdout_sha256"]).to have_sha256_digest
        expect(audit_events).to record_audit_sequence(
          "command_accepted", "process_started",
          "command_finished", request_id: "hello-001"
        )
      end
    end
  end
end
