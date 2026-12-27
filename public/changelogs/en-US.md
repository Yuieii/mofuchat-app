> [!WARNING]
> Currently using AI translation for now! \
> It hasn't been carefully proofread yet, so some terms may be inconsistent. \
> Please always refer to the original Traditional Chinese changelog if anything differs.

```md mofu-release
# v26.1227.0
## Changes
- In the message history search window, if the start date is after the end date, the two dates are now automatically swapped
## Fixes
- Attempted to fix an issue in the message history search window where scrolling to the bottom did not trigger loading more messages
```

```md mofu-release
# v26.1225.0
Merry Christmas! Here are some freshly baked bug fixes~
## Fixes
- Fixed an issue where gift subscription recipient names were not displayed properly
- Fixed an issue where the "Raid in Shared Chat" indicator was not displayed properly during Shared Chat
```

```md mofu-release
# v26.1220.0
## Added
- UX: You can now exclude specific users from chat messages
- YouTube: Added support for displaying user badges on chat messages
## Fixes
- YouTube: Fixed a bug where receiving a YouTube chat message could cause {{ PRODUCT_NAME }} to deadlock
```

```md mofu-release
# v26.1219.2
## Added
- UX: Starting from this version, update details will be displayed when an update is available
```

```md mofu-release
# v26.1219.1
## Changes
- UI: Adjusted theme colors for the primary color palette
- UX: Color sliders now display their current value on hover, just like regular sliders
```

```md mofu-release
# v26.1219.0
## Added
- UI: Added the Midnight theme
    - This theme is bound to dark mode; you must switch to dark mode first to see it
- UI: Added the Catppuccin theme series
    - Since Catppuccin only has one light variant, all Catppuccin themes appear identical in non-dark mode
## Changes
- UI: Adjusted colors of several components to support more themes
```

```md mofu-release
# v26.1217.1
## Added
- UI: Added a splash screen
## Changes
- UI: Adjusted when the window appears to prevent showing it before content is ready
    - This may cause the window to take slightly longer to appear
## Fixes
- Fixed an issue where the background material did not apply dark mode when opening {{ PRODUCT_NAME }}
- Fixed an issue on Windows where new windows had an opaque white background
    - Before: Very noticeable in dark mode and required resizing the window to clear
    - Now: Fixed
- Fixed an issue on macOS where notification sounds would stop playing after running in the background for a while
    - As a workaround, a nearly inaudible 20Hz sine wave is continuously played in the background to prevent macOS from suspending {{ PRODUCT_NAME }}'s audio system
    - Since this issue currently only occurs on macOS, this workaround is only enabled on macOS
```

```md mofu-release
# v26.1217.0
## Added
- UI: Added a copy message feature
- ||UI: Added developer mode, mainly for debugging||
## Fixes
- UI: Attempted to fix incorrect colors in certain dark mode views
- Fixed an issue on macOS where notification sounds would stop playing after running in the background for a while
    - As a workaround, a nearly inaudible 20Hz sine wave is continuously played in the background to prevent macOS from suspending {{ PRODUCT_NAME }}'s audio system
    - Since this issue currently only occurs on macOS, this workaround is only enabled on macOS
```

```md mofu-release
# v26.1216.2
## Fixes
- UI: Fixed an issue where the background material did not update immediately when switching to dark mode
    - Users using effects other than Windows 11 Mica may have experienced this
- Attempted to fix an issue where notification sounds might occasionally fail to play
- Fixed an issue on macOS where the start of the default notification sound was cut off
    - If you experience audio clipping at the start on macOS, try converting the file to an uncompressed format (.wav)
    - Alternatively, add about 50ms of silence to the beginning of the audio file
```

```md mofu-release
# v26.1216.1
## Changes
- UI: Changed the English font
- UI: Minor interface tweaks
## Fixes
- UI: Attempted to fix incorrect colors in certain dark mode views
```

```md mofu-release
# v26.1216.0
## Added
- UX: You can now configure notification sounds for chat messages
    - You can use the default sound or a custom audio file
    - You can preview the sound directly in settings
```

```md mofu-release
# v26.1214.2
## Fixes
- Cached data required for fetching messages to reduce latency from repeated requests
    - Reference: 700ms → 1ms
    - Twitch global badges cache duration: 24 hours
    - Twitch channel badges cache duration: 6 hours
    - Twitch user data cache duration: 1 hour
    - Twitch user subscription cache duration: 5 minutes
```

```md mofu-release
# v26.1214.1

## Added
- UI: Now displays a warning if the template server port is already in use on startup
- UI: Chat messages now display the date
- UI: Message history now supports sorting and searching by time
## Fixes
- Fixed an issue where the template server API did not output messages according to settings
```

```md mofu-release
# v26.1214.0

## Added
- UI: Implemented the message history UI
    - Can display messages recorded by OneComme, though a warning will be shown
## Fixes
- UI: Fixed a bug where long update history text overflowed outside its container
```

```md mofu-release
# v26.1212.0

## Added
- Initial implementation of message history
    - No UI yet, but the SQLite database file is already available
- UX: You can now import templates and message history from OneComme
    - This will overwrite existing templates and message history in {{ PRODUCT_NAME }}
- UX: You can now choose to receive chat messages without outputting them to the template
## Fixes
- Twitch: Channel Points messages can now be excluded
```

```md mofu-release
# v26.1206.0

## Added
- Twitch/UX: During Shared Chat, messages from other channels now display their source chat room
- UX: Added Twitch/YT related settings

## Fixes
- UX: Localized the color picker UI

## Changes
- Adjusted the `.json` settings file format and bumped the version number to 2
```

```md mofu-release
# v26.1205.1
## Added
- UX: Added a toggle switch to the hue slider below the color picker
    - Switches whether the hue slider reflects the current Saturation and Value settings
    - For example, when turned off and Saturation is 0, the hue slider appears in grayscale
    - For example, when turned on and Saturation is 0, the hue slider remains in full color
## Fixes
- UX: Fixed an issue where clicking the color picker without moving the mouse did not pick a color
## Changes
- Other minor UI adjustments
```

```md mofu-release
# v26.1205.0
## Added
- UX: The color picker now supports direct RGB Hex code input
- UX: Added a color wheel to the color picker for more intuitive hue selection
## Fixes
- UI: Corrected the color space label in the color picker (HSL → HSV)
- UI: Fixed an issue where dragging the color picker sliders did not update the displayed color in real time
- YouTube: Increased the chat polling interval to 1 second
```

```md mofu-release
# v26.1204.1
## Changes
- UI: Minor tweaks including dialogs and the update history view
## Fixes
- UI: Fixed some issues where dark mode colors were not applied correctly
```

```md mofu-release
# v26.1204.0
## Added
- Added built-in update history inside the app
- Experimental support for YouTube
    - Only supports basic chat display; memberships, Super Chats, etc. are not supported yet
## Fixes
- UI: Fixed an issue where the primary accent color was not applied in some places
## Changes
- UI: Switching between dark mode or primary colors now smoothly transitions colors
```

```md mofu-release
# v26.1203.6
## Added
- UX: Added self-update support
## Fixes
- Twitch: Fixed an issue where it did not reconnect after disconnecting
- UX: On platforms other than macOS, closing the window now asks whether to quit the app instead of keeping it running in the background
- UX: Prevented multiple instances of {{ PRODUCT_NAME }} from running simultaneously
```

```md mofu-release
# v26.1203.0
## Added
- UX: Shows a welcome screen on first launch with one-click OneComme settings import
- UI: {{ PRODUCT_NAME }} finally has a proper logo
## Fixes
- Twitch: Attempted to fix an issue where the login flow would not restart after a token expired or became invalid
- UX: On platforms other than macOS, closing the window now asks whether to quit the app instead of keeping it running in the background
- UX: Prevented multiple instances of {{ PRODUCT_NAME }} from running simultaneously
## Other
- First development release on GitHub
```