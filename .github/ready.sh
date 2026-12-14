#!/usr/bin/env bash
# The rule behind the "Ready to merge" check: reads GitHub's job results and decides whether a change may merge.
#
#   NEEDS           toJSON(needs): an object of job id to an object whose "result" is a string.
#   BUILD_OPTIONAL  The string true when a skipped build is acceptable; anything else means it is not.
#
# The rule fails closed. A required job passes only when its result is exactly "success", or when the job is build,
# the result is "skipped", and BUILD_OPTIONAL is exactly "true". Missing, empty, or malformed input blocks. Each
# blocking job is printed on its own line; exit 0 means ready, exit 1 means blocked.
set -euo pipefail

required=(linux macos msrv install build)

if [[ -z ${NEEDS-} ]]; then
  printf '%s\n' 'NEEDS is empty: no job results to check'
  exit 1
fi

if ! jobs=$(printf '%s' "$NEEDS" | jq -ce 'if type == "object" then . else error("not an object") end' 2>/dev/null); then
  printf '%s\n' 'NEEDS is not a JSON object of job results'
  exit 1
fi

build_optional=false
if [[ ${BUILD_OPTIONAL-} == true ]]; then
  build_optional=true
fi

if ! blocking=$(printf '%s' "$jobs" | jq -r \
  --argjson build_optional "$build_optional" \
  --arg required "${required[*]}" '
    ($required | split(" ")) as $jobs
    | [ $jobs[] as $job
        | ((.[$job] | if type == "object" then .result else null end) // "") as $result
        | select(
            $result != "success"
            and (($job == "build" and $result == "skipped" and $build_optional) | not)
          )
        | "\($job): \(if $result == "" then "no result" else $result end)" ]
    | .[]'); then
  printf '%s\n' 'NEEDS could not be read'
  exit 1
fi

if [[ -n $blocking ]]; then
  printf '%s\n' "$blocking"
  exit 1
fi

printf '%s\n' 'Ready to merge'
