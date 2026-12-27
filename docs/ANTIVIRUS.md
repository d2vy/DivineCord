# Antivirus warnings

DivineCord's installer is not signed with a paid code-signing certificate, it is new, and it contains a program that talks to Discord. Machine-learning scanners often warn about that combination. A VirusTotal result like **1/68** with a name such as `Suspicious.low.ml.score` is a generic guess, not a finding of malware.

## Check the file yourself
1. Compare its SHA-256 with the one published next to it on the release page (`DivineCordSetup-<version>.exe.sha256`):
   `certutil -hashfile DivineCordSetup-<version>.exe SHA256`
2. Build it from this source yourself (see the README) and compare behaviour.
3. Releases made by GitHub Actions are built from the public source on GitHub's own machines.

## If Microsoft Defender flags it
Submit the file as an incorrect detection: https://www.microsoft.com/wdsi/filesubmission . For another vendor, use its false-positive form. These reports are usually answered in a few days, and reputation grows as more people download the same file.

## What would remove the warnings for good
A code-signing certificate for the installer. Until then, only download DivineCord from this page.
