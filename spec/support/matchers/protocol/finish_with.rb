RSpec::Matchers.define :finish_with do |exit_code:,
  timed_out: nil, request_id: nil|
  match do |events|
    @events = events
    @event = events.find do |event|
      event["type"] == "command_finished" &&
        event["exit_code"] == exit_code &&
        (timed_out.nil? || event["timed_out"] == timed_out) &&
        (request_id.nil? || event["request_id"] == request_id)
    end
    !@event.nil?
  end
  failure_message do
    "expected completion exit=#{exit_code}, " \
      "timed_out=#{timed_out}; events: #{@events.inspect}"
  end
end
