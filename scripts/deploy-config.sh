# Te sourcen door de deploy-scripts. Leest de doelen en het geheimenpad uit de omgeving, met als terugval een lokaal
# bestand buiten de repo: ${XDG_CONFIG_HOME:-$HOME/.config}/pewpatrol/deploy.env (zie deploy.env.example).
# Waarden die al in de omgeving staan gaan voor op het bestand.
DEPLOY_ENV="${XDG_CONFIG_HOME:-$HOME/.config}/pewpatrol/deploy.env"
DEPLOY_VARS=(PEWPATROL_PROD_SSH PEWPATROL_DEMO_SSH PEWPATROL_GEHEIMEN PEWPATROL_BEHEERDERS PEWPATROL_DEMO_BEHEERDER SKIRMTAK_BRON)

deploy_config_laden() {
	local k
	local -A uit_omgeving=()
	for k in "${DEPLOY_VARS[@]}"; do [ -n "${!k+x}" ] && uit_omgeving[$k]="${!k}"; done
	if [ -f "$DEPLOY_ENV" ]; then
		# shellcheck disable=SC1090
		. "$DEPLOY_ENV"
	fi
	for k in "${!uit_omgeving[@]}"; do printf -v "$k" '%s' "${uit_omgeving[$k]}"; done
}

# deploy_vereist NAAM...: stopt met een duidelijke melding als een verplichte waarde ontbreekt
deploy_vereist() {
	local k ontbreekt=0
	for k in "$@"; do
		if [ -z "${!k:-}" ]; then
			echo "fout: $k is niet gezet. Zet hem in de omgeving of in $DEPLOY_ENV (voorbeeld: deploy.env.example)." >&2
			ontbreekt=1
		fi
	done
	return "$ontbreekt"
}

deploy_config_laden
