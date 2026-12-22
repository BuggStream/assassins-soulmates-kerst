#!/usr/bin/env bash
# Fails if anyone can pull this image from ghcr.io without logging in.
set -euo pipefail
image=$1

token=$(curl -sS "https://ghcr.io/token?service=ghcr.io&scope=repository:$image:pull" | jq -r '.token // empty')
status=$(curl -sS -o /dev/null -w '%{http_code}' \
	-H "Authorization: Bearer ${token:-none}" \
	-H 'Accept: application/vnd.oci.image.index.v1+json, application/vnd.oci.image.manifest.v1+json, application/vnd.docker.distribution.manifest.v2+json' \
	"https://ghcr.io/v2/$image/manifests/latest")

case $status in
401 | 403 | 404) echo "Private: an anonymous pull gets HTTP $status." ;;
200)
	echo "::error::ghcr.io/$image is public: anyone can pull it."
	exit 1
	;;
*)
	echo "::error::Could not tell whether ghcr.io/$image is private (HTTP $status)."
	exit 1
	;;
esac
