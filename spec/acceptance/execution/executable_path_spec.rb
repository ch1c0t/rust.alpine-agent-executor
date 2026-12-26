require_relative "../../spec_helper"

RSpec.describe "executable path validation" do
  include ExecutorHarness

  it "rejects relative executable paths" do
    with_executor do
      with_connected_port do |master|
        send_request(master, {
          protocol: 1, request_id: "relative-path",
          executable: "echo"
        })
        expect(read_event(master)).to reject_request(
          detail: "absolute", request_id: "relative-path"
        )
      end
    end
  end
end
