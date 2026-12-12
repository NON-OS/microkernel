# The helper of the fixture of check.sh, as test_helper.exs of the release
# starts ExUnit: with an exclusion of its own, which the runner keeps.
ExUnit.start(exclude: [:helper_excluded])
