RSpec::Matchers.define :reject_request do |detail: nil,
  request_id: nil|
  match do |actual|
    events = actual.is_a?(Array) ? actual : [actual]
    @event = events.find do |event|
      event["type"] == "request_rejected" &&
        (request_id.nil? || event["request_id"] == request_id)
    end
    @event && (detail.nil? ||
      @event["detail"].to_s.include?(detail))
  end
  failure_message do
    "expected rejected request containing #{detail.inspect}; " \
      "got #{@event.inspect}"
  end
end
