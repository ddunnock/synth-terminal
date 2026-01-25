# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take security vulnerabilities seriously. If you discover a security issue, please report it responsibly.

### How to Report

**Do NOT open a public GitHub issue for security vulnerabilities.**

Instead, please report vulnerabilities through one of these channels:

1. **GitHub Security Advisories** (Preferred)
   - Go to the [Security tab](../../security/advisories) of this repository
   - Click "Report a vulnerability"
   - Fill out the advisory form

2. **Email**
   - Send details to the repository maintainer
   - Include "SECURITY" in the subject line

### What to Include

Please include as much of the following information as possible:

- Type of vulnerability (e.g., command injection, privilege escalation, XSS)
- Full paths of affected source files
- Location of the vulnerable code (tag/branch/commit or direct URL)
- Step-by-step instructions to reproduce the issue
- Proof-of-concept or exploit code (if possible)
- Impact assessment

### Response Timeline

- **Acknowledgment**: Within 48 hours of report
- **Initial Assessment**: Within 7 days
- **Resolution Target**: Depends on severity
  - Critical: 7 days
  - High: 14 days
  - Medium: 30 days
  - Low: 60 days

### Disclosure Policy

- We will work with you to understand and resolve the issue
- We ask that you give us reasonable time to address the vulnerability before public disclosure
- We will credit you in the security advisory (unless you prefer to remain anonymous)

## Security Considerations

### Terminal Emulator Risks

SYNTH Terminal executes shell commands on your system. By design, it has the same capabilities as any terminal emulator:

- Commands run with your user privileges
- Shell configurations (`.bashrc`, `.zshrc`, etc.) are loaded
- Environment variables are accessible

### Best Practices

1. **Don't run untrusted commands** - As with any terminal, be cautious about commands from untrusted sources
2. **Keep the app updated** - Install updates to receive security fixes
3. **Review shell configurations** - Ensure your shell startup files don't contain malicious code

## Dependencies

We regularly audit and update our dependencies. Security updates are prioritized and typically released within 48 hours of a CVE announcement for critical dependencies.

### Dependency Monitoring

- **Rust dependencies**: Monitored via `cargo audit`
- **Node.js dependencies**: Monitored via Dependabot and `npm audit`
- **GitHub Actions**: Monitored via Dependabot
