RSpec::Matchers.define :have_sha256_digest do
  match { |value| value.is_a?(String) &&
    value.match?(/\A[0-9a-f]{64}\z/) }
  failure_message { "expected a lowercase SHA-256 digest" }
end
