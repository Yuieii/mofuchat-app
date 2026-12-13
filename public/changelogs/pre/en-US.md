```md mofu-release
# v26.1201.0
## Added
- Twitch: Initial support for Twitch notifications for announcements, subscriptions, raid
- Initial support for multiple backend, ex. Electron
```

```md mofu-release
# v26.1126.0
## Added
- Twitch: Implemented Hermes client to fetch channel point or custom power up redemptions of other channels (experimental)
    - This is not fully tested or verified, and the feature could be incomplete and can have errors
- UX: Added the ability to view backend logs
## Fixed
- macOS: Fixed the `Invalid Date` error when reading logs on macOS
```

```md mofu-release
# v26.1125.0
## Added
- Twitch: Initial support for Twitch redemption of channel points and custom power ups
- Twitch: Initial support for stream information, including Twitch viewer count, followers count, etc.
- Initial support for OneComme-compatible template server
```

```md mofu-release
# v26.1123.0
## Added
- UI: Initial support for dark mode
- UI: Minor adjustment for some of UI components
- UX: Added I18n support
## Changed
- The version number is now based on CalVer
## Fixed
- Twitch: Attempt to fix the issue where the app could not automatically relogin after the token has expired
```

```md mofu-release
# v0.0.1
2026-11-21
## Added
- UI: Initial support for accent color settings
- Twitch: Initial support for Twitch stream chat
```

```md mofu-release
# Initial version
2026-11-18
- UX: The settings format is based on OneComme, with additional fields for {{ PRODUCT_NAME }}
    - The OneComme settings are imported by default
- UI: The initial UI prototype is finished
- Twitch: Initial support for Twitch authentication flow
- The first day of development
```