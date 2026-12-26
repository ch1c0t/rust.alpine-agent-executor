require_relative "../../spec_helper"

RSpec.describe "literal command arguments" do
  include ExecutorHarness

  it "does not interpret shell metacharacters" do
    with_executor do
      with_connected_port do |master|
        marker = File.join(@directory, "not-a-command")
        text = "; touch #{marker}"
        events = run_request(
          master, id: "literal-001", executable: "/usr/bin/printf",
          args: ["%s", text]
        )
        expect(events).to emit_output(stream: "stdout", data: text)
        expect(events).to finish_with(exit_code: 0)
        expect(File).not_to exist(marker)
      end
    end
  end
end
