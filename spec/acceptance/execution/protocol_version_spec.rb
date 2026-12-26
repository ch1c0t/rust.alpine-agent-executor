require_relative "../../spec_helper"

RSpec.describe "protocol version validation" do
  include ExecutorHarness

  it "rejects unsupported protocol versions" do
    with_executor do
      with_connected_port do |master|
        send_request(master, {
          protocol: 99, request_id: "bad-version",
          executable: "/bin/true"
        })
        expect(read_event(master)).to reject_request(
          detail: "unsupported protocol version",
          request_id: "bad-version"
        )
      end
    end
  end
end
