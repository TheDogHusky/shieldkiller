#!/usr/bin/env bash

echo "Installing..."

sudo cp target/release/shieldkiller /usr/local/bin/shieldkiller
sudo cp macos/fr.classydev.ShieldKiller.plist /Library/LaunchDaemons/fr.classydev.ShieldKiller.plist
sudo chown root:wheel /Library/LaunchDaemons/fr.classydev.ShieldKiller.plist
sudo chmod 644 /Library/LaunchDaemons/fr.classydev.ShieldKiller.plist
sudo launchctl load -w /Library/LaunchDaemons/fr.classydev.ShieldKiller.plist

echo "Done."