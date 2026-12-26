RSpec::Matchers.define :emit_output do |stream:, data:,
  request_id: nil|
  match do |events|
    @chunks = events.select do |event|
      event["type"] == "output" && event["stream"] == stream &&
        (request_id.nil? || event["request_id"] == request_id)
    end
    @output = @chunks.map do |event|
      Base64.decode64(event["data_base64"])
    end.join
    !@chunks.empty? && @output == data
  end
  failure_message do
    "expected #{stream} output #{data.inspect}; got #{@output.inspect}"
  end
end
