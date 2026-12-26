#!/usr/bin/env bash
# Once, called by stack.sh: a nurse for the second ward, and the house – two wards, their beds and who works there.
set -euo pipefail

state=${SANATORIUM_STATE:?}
issuer="http://$KERNOID_HOST:$KERNOID_PORT"
kernoid=(kernoid --config "$state/kernoid.toml")
staff="$state/staff.json"

login=$(jq '{address: "ada@sanatorium.example", password: .password}' "$staff" \
    | curl -fsS "$issuer/v1/sessions" -H 'content-type: application/json' --data-binary @-)
tenant=$(jq -er .account.tenant <<<"$login")
authorization="authorization: Bearer $(jq -er .token <<<"$login")
kernoid-tenant: $tenant"
project=$(curl -fsS "$issuer/v1/projects" -H @- <<<"$authorization" | jq -er '.items[] | select(.name == "Sanatorium").id')

# Perhaps made by a start that broke off.
nurse=$(curl -fsS "$issuer/v1/accounts" -H @- <<<"$authorization" \
    | jq -r '.items[] | select(.address == "nico@sanatorium.example").id')
[ -n "$nurse" ] \
    || nurse=$("${kernoid[@]}" account add "$tenant" nico@sanatorium.example --name "Nico Moonbeam" | tail -n 1)
jq -r .password "$staff" | "${kernoid[@]}" account password "$nurse" >/dev/null
curl -fsS -o /dev/null -X PUT "$issuer/v1/projects/$project/authorizations/nurse/account/$nurse" -H @- <<<"$authorization"

jq --arg nurse "$nurse" '.starlight_nurse = $nurse' "$staff" >"$staff.new" && mv "$staff.new" "$staff"
cat >"$state/staff.txt" <<TEXT
Invented staff, for this copy only. They share one password:

  $(jq -r .password "$staff")

  nell@sanatorium.example     nurse on Moonflower
  nico@sanatorium.example     nurse on Starlight
  dahlia@sanatorium.example   doctor on both wards
  fern@sanatorium.example     front desk
  vera@sanatorium.example     no role: may not come in
  ada@sanatorium.example      administrator of the accounts, at $issuer/app/
TEXT

# Last, because its being there says that all of this is done.
cat >"$state/house.toml.new" <<TOML
# Wards, beds and who works there (kernoid's account ids). Read at every start.
[[ward]]
name = "Moonflower"
beds = ["Bed 1", "Bed 2", "Bed 3", "Bed 4"]
staff = ["$(jq -r .nurse "$staff")", "$(jq -r .doctor "$staff")"]

[[ward]]
name = "Starlight"
beds = ["Bed 1", "Bed 2", "Bed 3"]
staff = ["$nurse", "$(jq -r .doctor "$staff")"]
TOML
mv "$state/house.toml.new" "$state/house.toml"
