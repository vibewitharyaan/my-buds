#!/bin/sh
# Sign MyBuds with a stable local identity so macOS keeps the Bluetooth permission
# across rebuilds. Creates the identity on first use. Usage: sign.sh /path/MyBuds.app
set -eu

APP=${1:?usage: sign.sh /path/MyBuds.app}
CERT="MyBuds Local Signing"
KEYCHAIN="$HOME/Library/Keychains/login.keychain-db"

if ! security find-identity -v -p codesigning "$KEYCHAIN" 2>/dev/null | grep -q "$CERT"; then
    echo "creating code-signing identity: $CERT"
    TMP=$(mktemp -d)
    trap 'rm -rf "$TMP"' EXIT
    openssl req -x509 -newkey rsa:2048 -sha256 -days 3650 -nodes \
        -keyout "$TMP/key.pem" -out "$TMP/cert.pem" \
        -subj "/CN=$CERT" \
        -addext "keyUsage=critical,digitalSignature" \
        -addext "extendedKeyUsage=critical,codeSigning" >/dev/null 2>&1
    # macOS rejects a PKCS#12 with an empty password (MAC verification failed).
    PASS=$(openssl rand -hex 16)
    # macOS security(1) cannot read the modern PBES2/AES defaults; use the legacy PBE/MAC.
    openssl pkcs12 -export -out "$TMP/id.p12" \
        -inkey "$TMP/key.pem" -in "$TMP/cert.pem" -passout "pass:$PASS" \
        -keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -macalg sha1 >/dev/null 2>&1
    security import "$TMP/id.p12" -k "$KEYCHAIN" -P "$PASS" -T /usr/bin/codesign
    # User-domain trust is enough for codesign; the admin domain would ask for a password.
    security add-trusted-cert -r trustRoot -k "$KEYCHAIN" "$TMP/cert.pem"
fi

if ! security find-identity -v -p codesigning "$KEYCHAIN" 2>/dev/null | grep -q "$CERT"; then
    echo "could not create a valid codesigning identity: $CERT" >&2
    exit 1
fi

codesign --force --deep --options runtime --sign "$CERT" "$APP"
codesign --verify --deep --strict "$APP"
echo "signed: $APP"
