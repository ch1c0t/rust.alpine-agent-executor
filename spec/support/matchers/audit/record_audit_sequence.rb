RSpec::Matchers.define :record_audit_sequence do |*names,
  request_id: nil|
  match do |records|
    @records = records
    selected = records.select do |record|
      details = record["details"] || {}
      request_id.nil? || details["request_id"] == request_id
    end
    cursor = 0
    names.all? do |name|
      offset = selected[cursor..].index do |record|
        record["event"] == name
      end
      if offset
        cursor += offset + 1
        true
      else
        false
      end
    end
  end
  failure_message do
    actual = @records.map { |record| record["event"] }
    "expected audit order #{names.inspect}; got #{actual.inspect}"
  end
end
