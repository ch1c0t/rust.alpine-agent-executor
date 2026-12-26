RSpec::Matchers.define :record_event do |name, request_id: nil,
  details: {}|
  match do |records|
    @record = records.find do |record|
      actual = record["details"] || {}
      record["event"] == name &&
        (request_id.nil? || actual["request_id"] == request_id) &&
        details.all? { |key, value| actual[key] == value }
    end
    !@record.nil?
  end
  failure_message do
    "expected audit event #{name.inspect}; got #{@record.inspect}"
  end
end
