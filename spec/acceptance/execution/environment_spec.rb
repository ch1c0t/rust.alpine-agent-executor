require_relative "../../spec_helper"

RSpec.describe "environment validation" do
  include ExecutorHarness

  it "rejects loader and PATH environment overrides" do
    with_executor do
      with_connected_port do |master|
        send_request(master, {
          protocol: 1, request_id: "unsafe-env",
          executable: "/bin/true",
          env: {"LD_PRELOAD" => "/tmp/inject.so"}
        })
        expect(read_event(master)).to reject_request(
          detail: "environment", request_id: "unsafe-env"
        )
      end
    end
  end
end
