<!-- Purpose: Records the notable changes of each version. -->

**English** | [Русский](CHANGELOG.ru.md)

# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Arrow keys walk the images of the folder in the F3 viewer, and Enter opens a gallery of them.
- Images appear sooner: neighbours are decoded ahead, thumbnails load in parallel, and finished work no longer waits for the next poll of the keyboard (Linux and macOS).
- README in English and Russian with screenshots rendered from the program's interface.
- User guide, contributing guide, security policy, issue forms and a pull request template.
- A script and a workflow that keep the screenshots in step with the interface.
- A check that English and Russian documents have the same headings.

### Fixed

- A build for macOS needs no Homebrew on the Mac that runs it: OpenSSL is compiled in.
- An SFTP connection no longer waits forever for an SSH agent that keeps silent: it ends in an error after 5 seconds (Linux and macOS).

## [0.1.0]

The version in `Cargo.toml`. It has no tag and no published release, and its earlier history was consolidated into one commit, so changes before this changelog are not listed.
