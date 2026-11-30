# Microsoft Store submission (MSIX path)
The CI package uses a deliberately non-production identity. It is an unsigned candidate, not ready for installation or submission as-is.

1. The legitimate publisher must have an eligible Partner Center account, reserve the app name and obtain the exact Identity Name, Publisher and PublisherDisplayName from Product identity. Do not invent identity information or bypass account eligibility requirements.
2. Build the exact tested source and full package, then use packaging/Build-MSIX.ps1 with those real values and `-IconPath` pointing to the generated `venbu.ico` from the exact candidate build. Use the supported Windows SDK and the reserved four-part package version.
3. Validate the package and test the packaged full-trust app, child Java processes, local storage, account authentication and servicing. Include the required restricted capability explanation if Partner Center requests it.
4. Provide accurate descriptions, screenshots, support and privacy URLs, appropriate age/content declarations and third-party rights information. Describe Venbu as independent; do not imply endorsement.
5. Submit only after the release checklist passes. Store certification/signing is controlled by Microsoft. A separately distributed installer needs its own trusted publisher signing.
6. If the project publisher is not eligible to create a Partner Center account independently, use an eligible adult or organization acting legitimately as publisher.

Official references:
- https://learn.microsoft.com/en-us/windows/apps/publish/store-readiness-checklist
- https://learn.microsoft.com/en-us/windows/apps/publish/get-started
- https://www.minecraft.net/en-us/usage-guidelines
- https://www.minecraft.net/en-us/eula
