#!/usr/bin/env bash
# Once, called by stack.sh: a service account for the Sanatorium in kernoid. It may read which accounts there are, whether
# they are switched off and which roles they hold, and change nothing.
set -euo pipefail

state=${SANATORIUM_STATE:?}
issuer="http://$KERNOID_HOST:$KERNOID_PORT"

login=$(jq '{address: "ada@sanatorium.example", password: .password}' "$state/staff.json" \
    | curl -fsS "$issuer/v1/sessions" -H 'content-type: application/json' --data-binary @-)
authorization="authorization: Bearer $(jq -er .token <<<"$login")
kernoid-tenant: $(jq -er .account.tenant <<<"$login")"
# api <method> <path> [body]
api() {
    curl -fsS -X "$1" "$issuer$2" -H @- ${3:+-H 'content-type: application/json' --data-binary "$3"} <<<"$authorization"
}

api PUT /v1/roles/sanatorium_directory '{"permissions": ["directory.read"]}'
# Perhaps made by a start that broke off.
account=$(api GET '/v1/service-accounts?limit=500' | jq -r '[.items[] | select(.name == "Sanatorium").id][0] // empty')
[ -n "$account" ] || account=$(api POST /v1/service-accounts '{"name": "Sanatorium"}' | jq -er .id)
api PUT "/v1/roles/sanatorium_directory/account/$account"
before=$(api GET "/v1/service-accounts/$account/secrets" | jq -r '.items[].id')
secret=$(api POST "/v1/service-accounts/$account/secrets" '{}' | jq -er .secret)

project=$(api GET /v1/projects | jq -er '.items[] | select(.name == "Sanatorium").id')

cat >"$state/directory.toml.new" <<TOML
[directory]
client_id = "$account"
client_secret = "$secret"
project = "$project"
TOML
mv "$state/directory.toml.new" "$state/directory.toml"
# Those of an earlier run are of no use any more.
for old in $before; do api DELETE "/v1/service-accounts/$account/secrets/$old"; done
