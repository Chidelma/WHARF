# Security

## Reporting a problem

Please do not write about a security problem in a public issue or pull
request.

Report it privately on GitHub: open the
[Security page](https://github.com/Chidelma/WHARF/security) of this repository
and choose **Report a vulnerability**. Only you and the maintainers can read
the report.

If the button is not there, open an issue that asks for a private contact, and
put no details in it.

Please say:

- which version you use, and how it runs (container, K3s or directly);
- what an attacker can do, and from where (the network, a person, an app);
- the steps to see the problem.

Leave out real keys, passwords and private files.

## Which versions get fixes

Fixes go into the next release. Older releases get no fixes, so use the
[newest release](https://github.com/Chidelma/WHARF/releases/latest).

## What to know when you run Wharf

Wharf is made for a private network or a VPN, not for the open internet. The
[README](README.md) says how people, admins and apps are kept apart, and what
Wharf cannot protect. A way around those rules is a security problem: please
report it.
