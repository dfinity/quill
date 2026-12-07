# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [0.5.10] - 2026-12-07

- Human-readable output now also escapes control characters (and Unicode bidi overrides) in text printed outside the display templates: reject messages from canisters, NNS and GTC error messages, the method name shown by `send` before sending, and errors reported when a command fails.

## [0.5.9] - 2026-11-30

- `send` now checks that each message's request status query is for the signed request it accompanies, and refuses the whole file otherwise. Previously a tampered file could pair a message with the status query of another signed message, making `send` report that other request's outcome.

## [0.5.8] - 2026-11-30

- Fixed `neuron-manage --disburse-maturity-to` ignoring the subaccount of the destination account. Maturity was minted to the owner's default subaccount instead.

## [0.5.7] - 2026-11-25

- Proposal display (`get-proposal-info`, `list-proposals`) now prints a prominent warning when a proposal's action is of a type this version of quill does not recognize. Previously the action was silently omitted.
- Added display of `UpdateStandardEngineReplicaVersion` proposals.
- `FulfillSubnetRentalRequest` proposals now display the subnet that handles the initial DKG, when one is set.
- `ManageNetworkEconomics` proposals now display changes to voting power economics (when voting power starts decreasing, when following is cleared, and the minimum dissolve delay to vote). Previously a proposal changing only these displayed no changes.
- `BlessAlternativeGuestOsVersion` proposals now display the kernel command line and vCPU type of each launch measurement.
- `InstallCode` proposals now display their upgrade options (skipping the `pre_upgrade` hook, and keeping or replacing WASM main memory).
- `InstallCode`, `StopOrStartCanister` and `UpdateCanisterSettings` proposals now name the canister being acted on. Previously they named the canister that executes the proposal (root, or lifeline when root is the target).
- Updated to IC commit 00e4d8e3ee6081c1862e6119d63cffa76bd4af3d and Rust 1.99.1.

## [0.5.6] - 2026-11-18

- `quill send` now rejects messages whose `role` or `call_type` fields do not match the signed content. Previously an edited `role` could make the review display decode the signed arguments with the wrong interface, showing some fields as `null`.
- Human-readable output now escapes control characters (and Unicode bidi overrides) in displayed values, such as proposal titles and summaries, so they cannot drive the terminal.

## [0.5.5] - 2026-11-05

- `quill generate` and `quill decrypt-pem` now create key and seed files with owner-only permissions (`0600` on Unix), and refuse to write through symbolic links.
- Disbursing maturity to non-icrc1 addresses is disabled as some CEX does not support minting
  transactions well.
- Releases now include a Linux arm64 binary, `quill-linux-arm64`.
- Updated to rev b4b0230aa1ed1c94d3674a9a27d60b724edb5cd4.

## [0.5.4] - 2025-08-11

- Ledger support has been updated. Ledger devices can now be used to vote and follow, disburse neurons (but not neuron maturity), add hotkeys, and set neuron visibility; as well as stake new neurons or claim them from Genesis, and transfer to all types of NNS accounts.
- Added command for disbursing maturity from neurons, `quill neuron-manage --disburse-maturity`, with optional parameters `--disburse-maturity-percentage` and `--disburse-maturity-to`.
- Updated to rev c7993fa049275b6700df8dfcc02f90d0fca82f24, adding support for the `FulfillSubnetRentalRequest` proposal.
- `--refresh-followers` has been renamed to the more accurate `--refresh-following`.

## [0.5.3] - 2025-01-06

- Added `quill neuron-manage --refresh-followers`.

## [0.5.2] - 2024-12-05

- Fixed the display format of SNS sale tickets.

## [0.5.1] - 2024-10-31

- Added `quill neuron-manage --set-visibility`.

## [0.5.0] - 2024-07-10

- Overhauled PEM auth. PEM files are now password-protected by default, and must be used instead of seed files. Passwords can be provided interactively or with `--password-file`. Keys can be generated unencrypted with `quill generate --storage-mode plaintext`, and encrypted keys can be converted to plaintext with `quill decrypt-pem`.
- Overhauled output format. All commands should have human-readable output instead of candid IDL. Candid IDL format can be forced with `--raw`.
- Added support for setting the install mode for UpgradeSnsControlledCanister proposals.
- Removed support for claiming GTC neurons via Ledger devices.

## [0.4.4] - 2024-03-21

- Fixed `quill sns make-proposal` setting some fields to null.

## [0.4.3] - 2024-01-29

- Updated dependencies.

## [0.4.2] - 2023-06-21

- Added `--subaccount` to `quill public-ids`. (#201)
- Added Ledger support via `--ledger`. (#199)
- Added `--confirmation-text` to `quill sns pay`. (#195)
- Fixed `quill ckbtc update-balance` allowing the anonymous principal. (#191)
- Added `disburse`, `disburse-maturity`, `split-neuron`, and `follow-neuron` to `quill sns`. (#191)
- Added option to print DFN address for Genesis investors. (#184)
- Updated to new ICRC-1 account ID format. (#190)

## [0.4.1] - 2023-03-23

- Added release binaries for linux-gnu in addition to linux-musl on amd64. (#180)
- Fixed `quill generate` requiring authentication. (#181)
- Require an additional `--already-transferred` flag for the single-message form of `quill neuron-stake`. (#173)
- Added `--disburse-amount` and `--disburse-to` to `quill neuron-manage`. (#171)
- Accepts bare principals and ICRC-1 account IDs in `quill account-balance` and `quill transfer`. (#168)
- Allowed omitting the account ID in `quill account-balance`. (#167)
- Added `--from-subaccount` to `quill transfer` and `quill neuron-stake`. (#166)
- Added `--summary-path` to `quill sns make-upgrade-canister-proposal`. (#164)

## [0.4.0] - 2023-02-14

## Changed

- Require `--ticket-creation-time` in `quill sns pay`. (#159)
- `--proposal-path` in the `sns make-proposal` command expects the binary encoding
  of the proposal candid record. (#160)

## [0.3.3] - 2023-02-09

### Changed

- Remove the `EC PARAMETERS` section in the PEM file to match dfx. (#152)

### Added

- ckBTC commands and support. (#153)
- SNS commands and support (replaces sns-quill). (#154)
- Support the new sns sale payment flow for the ticketing system. (#156)

## [0.3.2] - 2023-01-13

### Changed
- Bump `openssl` crate to 0.10.45

## [0.3.1] - 2022-12-20

### Changed
- Added auto-staking maturity. (#141)
- Removed the ability to merge maturity, replaced with staking maturity. (#140)
- Removed range voting. (#139)

## [0.3.0] - 2022-10-11

### Added
- `neuron-manage register-vote`. (#132)
-  Range voting. (#136)
### Changed
- All command parameters have been moved to the end of the command. (#126)

### Fixed
- `quill generate` arg. (#131)

## [0.2.17] - 2022-07-13

### Fixed
- The generated PEM file now have correct `EC PARAMETERS` of secp256k1. (#124)

## [0.2.16] - 2022-06-22

### Added
- New command `replace-node-provider-id`. (#118)

### Changed
- All queries are performed as update equivalents, in order to certify their responses. (#115)
