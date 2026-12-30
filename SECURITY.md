# Security

The experimental interpreter is **not sandboxed** and should not run untrusted source in shared multi-user services. Do not expose arbitrary `inf run` execution through a public web endpoint. Future runtimes need input validation, resource quotas, filesystem boundaries and isolated execution. Never commit secrets. Report security vulnerabilities privately.
