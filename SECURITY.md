# Security policy

## Project status

SecuraScan is an MVP under active development. It is not a comprehensive vulnerability scanner, penetration-testing tool, or replacement for a professional security assessment.

## Reporting a vulnerability

Do not disclose an unpatched vulnerability, credential, or sensitive target information in a public issue. Contact the repository owner privately through the contact method on the owner's GitHub profile and include:

- A concise description
- The affected component and commit
- Reproduction steps or a minimal proof of concept
- Potential impact
- Suggested remediation, if known

Do not include real secrets or third-party personal data. Allow reasonable time for investigation before public disclosure.

## Responsible use

Only scan systems that you own or have explicit permission to test. Automated requests can create load, trigger monitoring, or violate service terms even when they do not attempt exploitation.

The current scanner performs limited HTTP analysis. It does not establish that a target is secure, and its findings may contain false positives or omit important risks.

## Deployment considerations

The backend rejects common non-public destinations, checks redirect targets, and
limits downloaded response bodies. An internet-accessible deployment should
still not be treated as hardened until network-level egress controls address DNS
rebinding and it includes request rate limits, authentication, monitoring,
logging controls, and production secret management.

Repository examples must contain placeholders or local-only credentials. Production secrets belong in the deployment platform's secret store or GitHub Actions secrets, never in source control.
