RSpec::Matchers.define :eventually do |expected,
  timeout: 2, interval: 0.02|
  supports_block_expectations
  match do |probe|
    @matcher = expected
    deadline = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    deadline += timeout
    @matched = false
    until @matched || Process.clock_gettime(
      Process::CLOCK_MONOTONIC
    ) >= deadline
      @actual = probe.call
      @matched = @matcher.matches?(@actual)
      sleep interval unless @matched
    end
    @matched
  end
  failure_message do
    "expected condition to eventually #{expected.description}; " \
      "last value: #{@actual.inspect}"
  end
end
