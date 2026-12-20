<!--
SPDX-FileCopyrightText: 2026 ceearrbee <hello@breve.im>
SPDX-License-Identifier: AGPL-3.0-or-later
-->

# Changelog

## 0.2.4 (2026-12-20)

Flatpak keyring on older systems, and a safer sign-in when the keyring can't be reached

- The Flatpak opens its saved session on Ubuntu 24.04, Debian 12 and other systems with an older D-Bus proxy
- A keyring that can't be reached no longer offers to delete the saved session at sign-in
- View Source opens on an unsupported or other technical event
- Help, Manage Rooms, Join a Room, the image viewer and widget windows can be tiled and maximized
- A crafted HEIC or AVIF file can no longer stall Remove picture details

## 0.2.3 (2026-12-18)

Moved account items to profile menu outside of the main menu

- Moved account items to profile menu outside of the main menu.

## 0.2.2 (2026-12-17)

Security update, tables in messages, search and pins across room upgrades

- Security update of the Matrix library that fixes two advisories, one of them critical
- Tables, captions and math show in messages
- Search and pins in an upgraded room cover the earlier room
- Remove picture details also cleans HEIC, AVIF and TIFF, and stops DNG, NEF, CR2 and CR3 camera files
- Ask to join a room that refuses a direct join
- The buddy list stays visible in a narrow window with no conversation

## 0.2.1 (2026-12-15)

Default profile at start, the list on either side, group moderation

- The launcher and Open at login open your default profile
- The buddy list and its icon column can each go on the right
- Select several members to remove, ban, mute or unmute them
- Right-click a name or picture in a conversation to mute, remove or ban

## 0.2.0 (2026-12-13)

First Public Release

- Buddy list, tabs, split panes and a window for each conversation
- Four layouts, from one window to one window per conversation
- Several accounts at once, each in its own profile
- Encryption, key backup, a recovery key, and verification by emoji or QR code
- Threads, replies, reactions, edits, pins and polls
- Spaces, room directory, and moderation with ban lists and bots
- Voice messages, video player, picture viewer, GIFs and stickers
- Skins, accent color, density and four message styles
- High contrast, reduced motion and interface size follow the system
