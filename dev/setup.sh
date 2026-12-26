#!/usr/bin/env bash
# Once, called by stack.sh: the Sanatorium in kernoid – its house, its three roles, its application – and invented staff.
set -euo pipefail

state=${SANATORIUM_STATE:?}
kernoid=(kernoid --config "$state/kernoid.toml")
last() { "${kernoid[@]}" "$@" | tail -n 1; }

instance=$(last instance add --name "Ophelia's Safe Sanatorium" --domain "$KERNOID_HOST")
tenant=$(last tenant add "$instance" --name "Ophelia's Safe Sanatorium")
last tenant add-domain "$tenant" sanatorium.example >/dev/null
last tenant verify-domain "$tenant" sanatorium.example --trust >/dev/null

password=$(openssl rand -hex 12)
# account <name before the @> <name>: makes it with the password above, prints its id.
account() {
    local id
    id=$(last account add "$tenant" "$1@sanatorium.example" --name "$2")
    printf '%s\n' "$password" | "${kernoid[@]}" account password "$id" >/dev/null
    echo "$id"
}

admin=$(account ada "Ada Admin")
last tenant grant "$tenant" --account "$admin" --role tenant_admin >/dev/null

project=$(last project add "$tenant" --name Sanatorium)
secret=$(openssl rand -hex 32)
application=$(printf '%s\n' "$secret" | "${kernoid[@]}" app add "$project" --name Sanatorium --secret-stdin \
    --redirect-uri "$SANATORIUM_URL/auth/callback" --post-logout-redirect-uri "$SANATORIUM_URL/goodbye" \
    | grep -oE '[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}' | head -n 1)
[ -n "$application" ] || { echo "kernoid did not name the application's id" >&2; exit 1; }

# Roles are given through kernoid's API, as its administrator.
issuer="http://$KERNOID_HOST:$KERNOID_PORT"
token=$(jq -n --arg password "$password" '{address: "ada@sanatorium.example", password: $password}' \
    | curl -fsS "$issuer/v1/sessions" -H 'content-type: application/json' --data-binary @- | jq -er .token)
# api <method> <path> [body]
api() {
    curl -fsS -o /dev/null -X "$1" "$issuer$2" -H @- ${3:+-H 'content-type: application/json' --data-binary "$3"} \
        <<<"authorization: Bearer $token
kernoid-tenant: $tenant"
}

# Only people with a role get in, and the Sanatorium is told which.
api PATCH "/v1/projects/$project" '{"role_assertion": true, "role_check": true}'
api PUT "/v1/applications/$application/options" "$(jq -n --arg uri "$SANATORIUM_URL/auth/backchannel-logout" \
    '{access_token_format: "opaque", consent_required: false, offline_access: false, backchannel_logout_uri: $uri}')"
api PUT "/v1/projects/$project/roles/nurse" '{"display_name": "Nurse"}'
api PUT "/v1/projects/$project/roles/doctor" '{"display_name": "Doctor"}'
api PUT "/v1/projects/$project/roles/front_desk" '{"display_name": "Front desk"}'

nurse=$(account nell "Nell Nightlight")
doctor=$(account dahlia "Dahlia Dewdrop")
desk=$(account fern "Fern Foxglove")
visitor=$(account vera "Vera Visitor")
api PUT "/v1/projects/$project/authorizations/nurse/account/$nurse"
api PUT "/v1/projects/$project/authorizations/doctor/account/$doctor"
api PUT "/v1/projects/$project/authorizations/front_desk/account/$desk"

cat >"$state/login.toml" <<TOML
[login]
issuer = "$issuer"
client_id = "$application"
client_secret = "$secret"
redirect_uri = "$SANATORIUM_URL/auth/callback"
# Plain HTTP, because everything is on this machine. Never on a real one.
allow_private = true
TOML

jq -n --arg password "$password" --arg nurse "$nurse" --arg doctor "$doctor" --arg desk "$desk" --arg visitor "$visitor" \
    '{password: $password, nurse: $nurse, doctor: $doctor, front_desk: $desk, visitor: $visitor}' >"$state/staff.json"
cat >"$state/staff.txt" <<TEXT
Invented staff, for this copy only. They share one password:

  $password

  nell@sanatorium.example     nurse
  dahlia@sanatorium.example   doctor
  fern@sanatorium.example     front desk
  vera@sanatorium.example     no role: may not come in
  ada@sanatorium.example      administrator of the accounts, at $issuer/app/
TEXT
