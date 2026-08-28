# Shield Killer

Are you like me: you own a macbook, you have a friend sharing their NordVPN with you, and you have a lot of selfhosted stuff that you sometimes use tailscale to connect to for security?

Well if so, you've probably run into this horrendous, atrocious and very miserable issue: a pretty awesome memory leak from NordVPN's threat protection shield process, giving the process a whopping 8 gigabytes of ram, making your macbook lag, bug and cut out audio.

If you've asked a LLM, it probably told you to use the MacOS app store app, so without threat protection pro (thanks to MacOS app store's app containerization), or give up on tailscale. But if you're any close to being me, you probably hated that answer as much as I did.

I already had to compromise a system-level vpn tunnel with tailscale for a userland tailscaled using a SOCKS5 proxy on my browser to access my ressources, I do NOT want to compromise my maybe-inexistent level of protection that I got for free.

So what? Well I got to the brute technique.

Since the MacOS homebrew version (or the dmg one) of NordVPN runs the Shield process as a LaunchDeamon process, you can kill it however you want and have it come back with clean ram usage!

So I made this stupid brute force Rust program, which simply monitors the ram usage of the `com.nordvpn.macos.Shield` process, and kills it if it gets any higher than 1 gigabyte (the process only takes up to 200 megs in my setup while using it with various programs, so this limit feels okay).

## Installing

Clone the repository and simply run the `install.sh` script:

```bash
git clone https://github.com/TheDogHusky/shieldkiller.git
cd shieldkiller
sudo chmod +x install.sh
./install.sh
```

## Development

You'll need Rust. Just open the repo in any IDE supporting Rust.

## Contributions

I accept any kind of contributions through PRs and Issues, though I don't think there's anything to add here except some rustier (more idiomatic) lines of code.