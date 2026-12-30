# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.20.0](https://github.com/prankstr/vibepanel/compare/v0.19.0...v0.20.0) (2026-12-30)


### Features

* **theme:** detect wallpapers set by noctalia ([#312](https://github.com/prankstr/vibepanel/issues/312)) ([bfbcfab](https://github.com/prankstr/vibepanel/commit/bfbcfab68932591c11f4c361c6014b36472d0a3d))

## [0.19.0](https://github.com/prankstr/vibepanel/compare/v0.18.0...v0.19.0) (2026-12-23)


### Features

* **compositor:** add native Umbriel support ([#310](https://github.com/prankstr/vibepanel/issues/310)) ([887c0aa](https://github.com/prankstr/vibepanel/commit/887c0aa03994b2e99bd3173a0ac5f85f7a7ad0a5))
* **popovers:** wrap keyboard navigation at the edges ([#306](https://github.com/prankstr/vibepanel/issues/306)) ([99be607](https://github.com/prankstr/vibepanel/commit/99be607d3d5fbb4879df0c298445f3d1a6b182d3))
* power menu and shared [power] config ([#309](https://github.com/prankstr/vibepanel/issues/309)) ([2756a1b](https://github.com/prankstr/vibepanel/commit/2756a1b7da858a8e1297ee61e3029a67d29c0c93))


### Bug Fixes

* **power_menu:** make tiles round and hints less pronounced ([#311](https://github.com/prankstr/vibepanel/issues/311)) ([ba6aa7f](https://github.com/prankstr/vibepanel/commit/ba6aa7f2751540772759c18e632bab8060bae4b8))

## [0.18.0](https://github.com/prankstr/vibepanel/compare/v0.17.2...v0.18.0) (2026-11-27)


### Features

* **popovers:** add hjkl as navigation keys and improve pathing ([#282](https://github.com/prankstr/vibepanel/issues/282)) ([b3468e3](https://github.com/prankstr/vibepanel/commit/b3468e3d4bec15802eda1130b0e9d0ed45fa68e5))
* **quick_settings:** execute the primary action on row click instead of separate button ([#302](https://github.com/prankstr/vibepanel/issues/302)) ([681a282](https://github.com/prankstr/vibepanel/commit/681a2828e21217356de3b664c5dbda6c18f8bb7b))
* **quick_settings:** make the wifi icon signal aware ([#304](https://github.com/prankstr/vibepanel/issues/304)) ([6768c6f](https://github.com/prankstr/vibepanel/commit/6768c6ff7765f7c4b9d4ff0495eeee2f19441f28))
* **taskbar:** full support for hyprland ([#290](https://github.com/prankstr/vibepanel/issues/290)) ([2be59aa](https://github.com/prankstr/vibepanel/commit/2be59aa148205826852bc8ec21296c30fa211c71))
* **taskbar:** full support for sway ([#289](https://github.com/prankstr/vibepanel/issues/289)) ([41ad537](https://github.com/prankstr/vibepanel/commit/41ad53749ce92f42b1c3be7283b959c3e885c817))
* **taskbar:** support more compositors via wlr-foreign-toplevel ([#288](https://github.com/prankstr/vibepanel/issues/288)) ([6febf8c](https://github.com/prankstr/vibepanel/commit/6febf8c16efbd1d0c1c623206cab84ea0a9912f4))
* **wayland:** add support for the ext-workspace protocol ([#284](https://github.com/prankstr/vibepanel/issues/284)) ([dae23cf](https://github.com/prankstr/vibepanel/commit/dae23cf249416557901015b54e156dd74aa4a837))
* **wayland:** add window titles via wlr-foreign-toplevel ([#285](https://github.com/prankstr/vibepanel/issues/285)) ([0cf7448](https://github.com/prankstr/vibepanel/commit/0cf7448ee9ffb1359d03c59c7723ded025b8c22b))
* **workspaces:** add option to show open windows in workspace widget ([#287](https://github.com/prankstr/vibepanel/issues/287)) ([1b620e2](https://github.com/prankstr/vibepanel/commit/1b620e2737b705b5dc82f0c23c9b83563a51a3d4))
* **workspaces:** new sliding animation when using index or name labels ([1b620e2](https://github.com/prankstr/vibepanel/commit/1b620e2737b705b5dc82f0c23c9b83563a51a3d4))


### Bug Fixes

* **config:** treat spacers with unusable widths as flexible ([30357dc](https://github.com/prankstr/vibepanel/commit/30357dc64c3ffce2187784ec32552e6c5b5e6da1))
* **keyboard-layout:** show US/UK for English layout variants ([30357dc](https://github.com/prankstr/vibepanel/commit/30357dc64c3ffce2187784ec32552e6c5b5e6da1))
* **lint:** satisfy clippy 1.100 ([1668fcc](https://github.com/prankstr/vibepanel/commit/1668fccad134b05a5347a2bca2899548392ba036))
* **media:** keep a separator when a middle template token is missing ([30357dc](https://github.com/prankstr/vibepanel/commit/30357dc64c3ffce2187784ec32552e6c5b5e6da1))
* **notifications:** free toasts after they close ([#286](https://github.com/prankstr/vibepanel/issues/286)) ([efffcfe](https://github.com/prankstr/vibepanel/commit/efffcfe3deca2248cc0ae392df77e54a05c5bf02))
* **notifications:** rebuild links so GTK accepts them ([30357dc](https://github.com/prankstr/vibepanel/commit/30357dc64c3ffce2187784ec32552e6c5b5e6da1))
* popover sizing and placement ([#299](https://github.com/prankstr/vibepanel/issues/299)) ([30ad768](https://github.com/prankstr/vibepanel/commit/30ad768220f91419aae80ace4bbbe886ac42fe90))
* **quick_settings:** hide Wi-Fi controls when there is no Wi-Fi adapter ([#303](https://github.com/prankstr/vibepanel/issues/303)) ([7be438e](https://github.com/prankstr/vibepanel/commit/7be438e2297e1c82717150c6e0d64f9b6a32c659))
* **quick_settings:** keep device and network menus open while scanning([#301](https://github.com/prankstr/vibepanel/issues/301)) ([f4fd77a](https://github.com/prankstr/vibepanel/commit/f4fd77aed893e7786388f8363ccd65341ed98f77))
* **quick_settings:** use Wayland idle-inhibit protocol for inhibitor ([#298](https://github.com/prankstr/vibepanel/issues/298)) ([da74733](https://github.com/prankstr/vibepanel/commit/da74733604f9136d702d9f3c4d53a8f4e948dbc0))
* **tray:** open right-click menus for tray icons without a built-in menu ([#292](https://github.com/prankstr/vibepanel/issues/292)) ([8f55520](https://github.com/prankstr/vibepanel/commit/8f55520ffedc70d991cf92aa62e839fc4fe528b9))
* **updates:** fall back to the default for a negative check_interval ([30357dc](https://github.com/prankstr/vibepanel/commit/30357dc64c3ffce2187784ec32552e6c5b5e6da1))
* **updates:** skip ignored packages from pacman and paru ([30357dc](https://github.com/prankstr/vibepanel/commit/30357dc64c3ffce2187784ec32552e6c5b5e6da1))

## [0.17.2](https://github.com/prankstr/vibepanel/compare/v0.17.1...v0.17.2) (2026-10-25)


### Bug Fixes

* **niri:** avoid a possible freeze when windows and workspaces change at once ([1870033](https://github.com/prankstr/vibepanel/commit/1870033866c00636acdcc4bf3215da7a625c8af8))
* **taskbar:** keep a dragged window on its own monitor and workspace on Niri ([1870033](https://github.com/prankstr/vibepanel/commit/1870033866c00636acdcc4bf3215da7a625c8af8))
* **workspaces:** keep window counts in tooltips up to date on Niri ([1870033](https://github.com/prankstr/vibepanel/commit/1870033866c00636acdcc4bf3215da7a625c8af8))
* **workspaces:** show named workspaces on Hyprland 0.57 ([cbdb878](https://github.com/prankstr/vibepanel/commit/cbdb878b2b83e4fe5773ad8dfdcbefb1d4290004))


### Performance Improvements

* **hyprland:** process each workspace and window change once instead of twice ([cbdb878](https://github.com/prankstr/vibepanel/commit/cbdb878b2b83e4fe5773ad8dfdcbefb1d4290004))

## [0.17.1](https://github.com/prankstr/vibepanel/compare/v0.17.0...v0.17.1) (2026-10-24)


### Bug Fixes

* **battery:** use low_threshold for the low battery style ([5ab986a](https://github.com/prankstr/vibepanel/commit/5ab986a7750ffa8635b698b643e97d36e56c23cb))
* **icons:** improve GTK icon fallbacks and live theme switching ([#277](https://github.com/prankstr/vibepanel/issues/277)) ([5bfdbaf](https://github.com/prankstr/vibepanel/commit/5bfdbaf05850c1e53a355ce12fcbff811b37be6f))
* **icons:** render Bluetooth trackpad device icons correctly ([#261](https://github.com/prankstr/vibepanel/issues/261)) ([47f4120](https://github.com/prankstr/vibepanel/commit/47f4120df13aab2c15b5d2bf5cf60ef402af2b48))
* **media:** hide the media widget on every monitor while the pop-out is open ([#272](https://github.com/prankstr/vibepanel/issues/272)) ([7214b3e](https://github.com/prankstr/vibepanel/commit/7214b3ed13e4c3608c535146a0a4bf7eb416132e))
* **network:** prompt for Wi-Fi passwords requested by NetworkManager ([#260](https://github.com/prankstr/vibepanel/issues/260)) ([39d8ac1](https://github.com/prankstr/vibepanel/commit/39d8ac154b1d6783279fe3dd276657de5e84046a))
* **network:** show the correct mobile network type ([#270](https://github.com/prankstr/vibepanel/issues/270)) ([77cebb9](https://github.com/prankstr/vibepanel/commit/77cebb94752f0e54144be5c2357f14c216408357))
* **notifications:** keep toasts with a timeout of 0 until dismissed ([5ab986a](https://github.com/prankstr/vibepanel/commit/5ab986a7750ffa8635b698b643e97d36e56c23cb))
* **popover:** allow the click-catcher be tinted from CSS again ([5ab986a](https://github.com/prankstr/vibepanel/commit/5ab986a7750ffa8635b698b643e97d36e56c23cb))
* **quick_settings:** allow restyling sliders from style.css ([#264](https://github.com/prankstr/vibepanel/issues/264)) ([2757998](https://github.com/prankstr/vibepanel/commit/27579987e10f6be95608b3753db04727a7f8fea1))
* **quick_settings:** grey out disabled audio sliders ([2757998](https://github.com/prankstr/vibepanel/commit/27579987e10f6be95608b3753db04727a7f8fea1))
* **taskbar:** hide VibePanel's own windows such as the media pop-out ([#267](https://github.com/prankstr/vibepanel/issues/267)) ([e8fda68](https://github.com/prankstr/vibepanel/commit/e8fda68100304540c49693dcacda8189da2d0cf3))
* **updates:** count dnf upgrades correctly in any locale ([#265](https://github.com/prankstr/vibepanel/issues/265)) ([81becaa](https://github.com/prankstr/vibepanel/commit/81becaa199e76501dec7cde8a1b33638c08faf44))
* **updates:** respect check_interval and check on startup ([#274](https://github.com/prankstr/vibepanel/issues/274)) ([cef0ccd](https://github.com/prankstr/vibepanel/commit/cef0ccd090b67249e54591622f8e105ca964b9a0))
* **vpn:** show the actual VPN type instead of always OpenVPN ([#266](https://github.com/prankstr/vibepanel/issues/266)) ([25c9e4a](https://github.com/prankstr/vibepanel/commit/25c9e4a731187c8a482ea10c95c6ac96f023ab10))


### Performance Improvements

* cut redundant work in system polling, icons and VPN ([#275](https://github.com/prankstr/vibepanel/issues/275)) ([8250e2e](https://github.com/prankstr/vibepanel/commit/8250e2e210e3790187feb68845a9c9eb310bd279))
* **layer-shell:** destroy click-catcher on close ([#271](https://github.com/prankstr/vibepanel/issues/271)) ([a9a7cff](https://github.com/prankstr/vibepanel/commit/a9a7cff24475bfa3d5c97a18ae36179dcc085603))
* **media:** wake the CPU and compositor less while media plays ([#269](https://github.com/prankstr/vibepanel/issues/269)) ([4ee5ccb](https://github.com/prankstr/vibepanel/commit/4ee5ccbb224fe8644959e6900354950b4333bb38))

## [0.17.0](https://github.com/prankstr/vibepanel/compare/v0.16.1...v0.17.0) (2026-10-17)


### ⚠ BREAKING CHANGES

* **deps:** vibepanel now requires GTK 4.22 or newer. Users on older GTK (for example Fedora 43, Debian 13 or Ubuntu 24.04) should stay on v0.16.x.

### Features

* **bar:** auto_hide ([#235](https://github.com/prankstr/vibepanel/issues/235)) ([b76d46a](https://github.com/prankstr/vibepanel/commit/b76d46abea5ec5bc5778567611ea77b8ca826c96))
* **i18n:** add localization support and simplified Chinese ([#253](https://github.com/prankstr/vibepanel/issues/253)) ([403c07a](https://github.com/prankstr/vibepanel/commit/403c07ab00f3f672c6d01d1d5401c3f7131005e6))
* **polkit:** add opt-in polkit authentication agent ([#238](https://github.com/prankstr/vibepanel/issues/238)) ([dd12cca](https://github.com/prankstr/vibepanel/commit/dd12ccac7383eff9ee4170b51c40c1f2404e8325))
* **popover:** restyle text and password entries and use the accent color for their focus ring ([dd12cca](https://github.com/prankstr/vibepanel/commit/dd12ccac7383eff9ee4170b51c40c1f2404e8325))
* **quick_settings:** add QR code sharing for active Wi-Fi networks ([#222](https://github.com/prankstr/vibepanel/issues/222)) ([67d31d2](https://github.com/prankstr/vibepanel/commit/67d31d24ac02f5303059914c4ed0d21c19498804))
* **quick-settings:** animate Wi-Fi QR dialog open and close ([e597140](https://github.com/prankstr/vibepanel/commit/e59714035426e8fe08ade58c417af3329160843a))
* **quicksettings:** refined network section headers ([#249](https://github.com/prankstr/vibepanel/issues/249)) ([1b58fa8](https://github.com/prankstr/vibepanel/commit/1b58fa84c94c705ef3de7a80b28f245a6136255a))
* **system:** add drive usage to system popover and disk widget ([#234](https://github.com/prankstr/vibepanel/issues/234)) ([09803c1](https://github.com/prankstr/vibepanel/commit/09803c19a19bbeff134d85200e1dd5144b2af81b))
* **updates:** add update_command option for custom upgrade scripts ([#254](https://github.com/prankstr/vibepanel/issues/254)) ([e88b232](https://github.com/prankstr/vibepanel/commit/e88b232b3308d9ca04c7f3363f458b08fed3cb64))
* **window-title:** add filter_by_output to show the focused window on every bar ([#247](https://github.com/prankstr/vibepanel/issues/247)) ([2fe6cec](https://github.com/prankstr/vibepanel/commit/2fe6cecd445cdfb2adc39278cf5674c6a6a039fd))
* **workspace:** scroll to change workspace when hovering widget([#226](https://github.com/prankstr/vibepanel/issues/226)) ([1528cf8](https://github.com/prankstr/vibepanel/commit/1528cf8e0a5cf9a91bc3716775737c761c70360a))


### Bug Fixes

* **bar:** pin smart bar and reserve space in mango overview and special tag ([#236](https://github.com/prankstr/vibepanel/issues/236)) ([b55efd8](https://github.com/prankstr/vibepanel/commit/b55efd8bf0dccc3bf70c9ac96019fd4f262644bb))
* **blur:** use GTK's native blur on GTK &gt;= 4.23.3 ([#245](https://github.com/prankstr/vibepanel/issues/245)) ([405cae4](https://github.com/prankstr/vibepanel/commit/405cae4bf0bb0cf74d60bc40bb225509189734d3))
* **hyprland:** switch keyboard layout on the current keyboard instead of all ([29a1eaf](https://github.com/prankstr/vibepanel/commit/29a1eaf2a0443fc94d72da19dabc1d10a079c354))
* **mango/taskbar:** filter special tag clients ([#229](https://github.com/prankstr/vibepanel/issues/229)) ([14d8283](https://github.com/prankstr/vibepanel/commit/14d82833ae41419ce83c9400b13f9254e0cc810a))
* **network:** don't delete known wifi profiles on failed connection attempt ([#220](https://github.com/prankstr/vibepanel/issues/220)) ([2c1f77b](https://github.com/prankstr/vibepanel/commit/2c1f77b3a59781dce4ec383227ccf05366722611))
* **network:** fix crash and restore Wi-Fi/VPN after NetworkManager restart ([#232](https://github.com/prankstr/vibepanel/issues/232)) ([386c059](https://github.com/prankstr/vibepanel/commit/386c059093e667def325dbf551a3175e68e0b069))
* **niri:** keep the window title while a popover or launcher has focus ([2fe6cec](https://github.com/prankstr/vibepanel/commit/2fe6cecd445cdfb2adc39278cf5674c6a6a039fd))
* **nix:** provide session bus config for integration tests ([#233](https://github.com/prankstr/vibepanel/issues/233)) ([3656b2a](https://github.com/prankstr/vibepanel/commit/3656b2ab0127b9eb532ab0f8804eebc4a56c00dc)), closes [#230](https://github.com/prankstr/vibepanel/issues/230)
* **notifications:** advertise x-kde-origin-name to avoid site data in message ([#240](https://github.com/prankstr/vibepanel/issues/240)) ([e68b602](https://github.com/prankstr/vibepanel/commit/e68b6026f6bc2a6cfe00ebe4ee6329831e0a2d2a))
* **notifications:** use foreground color for dismiss buttons ([#225](https://github.com/prankstr/vibepanel/issues/225)) ([3aa9e7a](https://github.com/prankstr/vibepanel/commit/3aa9e7a2864b0a138641223b7add3eef756cf7bc))
* **popover:** finish close animation once content is barely visible so compositor layer blur no longer lingers ([e597140](https://github.com/prankstr/vibepanel/commit/e59714035426e8fe08ade58c417af3329160843a))
* **popover:** keep popover drop shadow when a control inside it has focus ([e597140](https://github.com/prankstr/vibepanel/commit/e59714035426e8fe08ade58c417af3329160843a))
* **popover:** make the click-catcher fully transparent ([#248](https://github.com/prankstr/vibepanel/issues/248)) ([66fb4e2](https://github.com/prankstr/vibepanel/commit/66fb4e237bb45d6390faa723923b31f3d785a4fe))
* **popover:** open IPC-toggled popovers on the focused monitor on Hyprland ([#246](https://github.com/prankstr/vibepanel/issues/246)) ([29a1eaf](https://github.com/prankstr/vibepanel/commit/29a1eaf2a0443fc94d72da19dabc1d10a079c354))
* **popover:** reopen a popover that was hidden while already hidden ([e597140](https://github.com/prankstr/vibepanel/commit/e59714035426e8fe08ade58c417af3329160843a))
* **quicksettings:** clip hold progress animation to rounded corners ([#255](https://github.com/prankstr/vibepanel/issues/255)) ([b326ea4](https://github.com/prankstr/vibepanel/commit/b326ea43ef529e76e264956650e53df6b5670fec))
* **sway:** only clear the title on the focused bar when switching to an empty workspace ([2fe6cec](https://github.com/prankstr/vibepanel/commit/2fe6cecd445cdfb2adc39278cf5674c6a6a039fd))
* **vpn:** ignore stale auth-dialog results in secret agent ([#257](https://github.com/prankstr/vibepanel/issues/257)) ([c99900e](https://github.com/prankstr/vibepanel/commit/c99900ecd71dfff9a6a6661c37d937ec14cc57e7))
* **window_title:** bars now show their output's window right away instead of starting blank ([2fe6cec](https://github.com/prankstr/vibepanel/commit/2fe6cecd445cdfb2adc39278cf5674c6a6a039fd))
* **window-title:** follow each monitor's own windows on Hyprland ([29a1eaf](https://github.com/prankstr/vibepanel/commit/29a1eaf2a0443fc94d72da19dabc1d10a079c354))


### Miscellaneous

* **deps:** require GTK 4.22 and update gtk4-rs to 0.11 ([#244](https://github.com/prankstr/vibepanel/issues/244)) ([37208c8](https://github.com/prankstr/vibepanel/commit/37208c847e8aca834426bf029fc0bb223efd44d6))

## [0.16.1](https://github.com/prankstr/vibepanel/compare/v0.16.0...v0.16.1) (2026-08-27)


### Bug Fixes

* **config:** simplify hot reload handling ([#210](https://github.com/prankstr/vibepanel/issues/210)) ([ecc6e96](https://github.com/prankstr/vibepanel/commit/ecc6e961f32b09fb32411e800aad9e4286fa540b))
* **notifications:** pass activationToken so windows focus when clicking ([556da0a](https://github.com/prankstr/vibepanel/commit/556da0ab7c6c0db3bef38d15a2c78e69a0af430b))
* **notifications:** truncate and add show more to toasts ([#217](https://github.com/prankstr/vibepanel/issues/217)) ([738373f](https://github.com/prankstr/vibepanel/commit/738373f8e518aa12a0b8acb36b646adf78ac7348))
* **quick_settings:** idle inhibitor no longer prevents sleep ([#216](https://github.com/prankstr/vibepanel/issues/216)) ([581be81](https://github.com/prankstr/vibepanel/commit/581be81925943d45526e79eaae8f531414b7bfaa))

## [0.16.0](https://github.com/prankstr/vibepanel/compare/v0.15.0...v0.16.0) (2026-08-14)


### Features

* **battery:** add battery alerts ([#177](https://github.com/prankstr/vibepanel/issues/177)) ([eba4c5f](https://github.com/prankstr/vibepanel/commit/eba4c5f28f221e195ab894006bcdbbf7c3bf64c7))
* **clock:** add DankCalendar event integration ([28b2a73](https://github.com/prankstr/vibepanel/commit/28b2a7372d768c8f2c3b705118dcb5280ee165df))
* **clock:** add DankCalendar event support ([6eadc66](https://github.com/prankstr/vibepanel/commit/6eadc668b9d5cc66fa155f0bd86ed2fd1c3ca30c))
* **cpu, memory, gpu:** add stable width option to reduce visual jitter ([#174](https://github.com/prankstr/vibepanel/issues/174)) ([4331264](https://github.com/prankstr/vibepanel/commit/4331264f728fe9e26afe95bd4f117663629f0d44))
* **css:** support relative imports with hot reload ([#201](https://github.com/prankstr/vibepanel/issues/201)) ([92063a3](https://github.com/prankstr/vibepanel/commit/92063a36833ca8eda61a02485f8bfadcc73e1d43))
* **gpu:** support multiple GPUs and improve metrics display ([c05ca43](https://github.com/prankstr/vibepanel/commit/c05ca43ff78afd219a65d0b98f459c9165e7c45c))
* **gpu:** support multiple GPUs and improve widget and popover([#158](https://github.com/prankstr/vibepanel/issues/158)) ([c05ca43](https://github.com/prankstr/vibepanel/commit/c05ca43ff78afd219a65d0b98f459c9165e7c45c))
* **mango:** add mango layout widget ([#202](https://github.com/prankstr/vibepanel/issues/202)) ([b331951](https://github.com/prankstr/vibepanel/commit/b331951093f4dcb10fa1320c563c9b17c4819bd3))
* **notifications:** add unread count CLI ([#194](https://github.com/prankstr/vibepanel/issues/194)) ([60c110d](https://github.com/prankstr/vibepanel/commit/60c110d39de5fb37e56bac5d548802c0c6da85f2))
* **quick_settings:** add per-stream audio controls ([#186](https://github.com/prankstr/vibepanel/issues/186)) ([6bf40fe](https://github.com/prankstr/vibepanel/commit/6bf40fe53af32b9b5fe2bb0b7b47da2f0ea32559))
* **quick_settings:** remember expanded menu state ([#187](https://github.com/prankstr/vibepanel/issues/187)) ([8e0eb03](https://github.com/prankstr/vibepanel/commit/8e0eb038ae07eac7562c24cf134b29ec0a5c10e3))
* **spacer:** fill space even when no center section ([724cf7f](https://github.com/prankstr/vibepanel/commit/724cf7f27002f68ac687506f25a25886284f1655))
* **widgets:** automaticallty merge clock+weather group and enable popover weather ([#169](https://github.com/prankstr/vibepanel/issues/169)) ([724cf7f](https://github.com/prankstr/vibepanel/commit/724cf7f27002f68ac687506f25a25886284f1655))
* **widgets:** system popover rework ([#206](https://github.com/prankstr/vibepanel/issues/206)) ([97c520e](https://github.com/prankstr/vibepanel/commit/97c520ef0fa11ab4960760e20a9f7f13a6798275))


### Bug Fixes

* **bar:** improve popover dismissal ([#175](https://github.com/prankstr/vibepanel/issues/175)) ([506a801](https://github.com/prankstr/vibepanel/commit/506a801647b253e5696959612cbc7853208c6f81))
* **config:** stabilize reload fingerprints ([b53e910](https://github.com/prankstr/vibepanel/commit/b53e910187e90a760d35050df821da50e4a14717))
* **icons:** restore Material font after Pango font map resets ([#191](https://github.com/prankstr/vibepanel/issues/191)) ([b7e0eab](https://github.com/prankstr/vibepanel/commit/b7e0eab28bd400ba6168f1d5131eaf5f7f2ae025))
* **keyboard-layout:** refresh hyprland keyboard on mismatch ([02e9777](https://github.com/prankstr/vibepanel/commit/02e97777bf328124bf1629a896f10185b36cb229)), closes [#165](https://github.com/prankstr/vibepanel/issues/165)
* **media:** improve browser artwork and seek handling ([#205](https://github.com/prankstr/vibepanel/issues/205)) ([2760b90](https://github.com/prankstr/vibepanel/commit/2760b904a0c295e16bd5c74cf2f72b7745473690))
* **media:** render mpv-mpris embedded art and crisp fallback icon ([#173](https://github.com/prankstr/vibepanel/issues/173)) ([05040b4](https://github.com/prankstr/vibepanel/commit/05040b4c2e999cafb5cd80dfa1157ede024fed2d))
* **network:** prevent crash after repeated connection failures ([#183](https://github.com/prankstr/vibepanel/issues/183)) ([ed34f9a](https://github.com/prankstr/vibepanel/commit/ed34f9af2462ab088dd0847b06bb9f158f70217b))
* **nix:** bump flake versions, fixes [#189](https://github.com/prankstr/vibepanel/issues/189) ([51d9b30](https://github.com/prankstr/vibepanel/commit/51d9b30a43190fc14fbc2402014c2bb9111ccbba))
* **nix:** improve NVIDIA compatibility for flake builds ([#192](https://github.com/prankstr/vibepanel/issues/192)) ([6214a3b](https://github.com/prankstr/vibepanel/commit/6214a3b4fdad477f9b82f1952989902a5b22f119))
* **notifications:** keep toast slack without shadows ([9e3aecd](https://github.com/prankstr/vibepanel/commit/9e3aecdf871888cf310927c025920778dbc4a88b)), closes [#171](https://github.com/prankstr/vibepanel/issues/171)
* **popover:** handle close-animation reversal ([a950b53](https://github.com/prankstr/vibepanel/commit/a950b53746134984fac011bdd4937215dab23cc5))
* **spacer:** prevent multiple groups from expanding ([724cf7f](https://github.com/prankstr/vibepanel/commit/724cf7f27002f68ac687506f25a25886284f1655))
* **theme:** make sure no gtk chrome leaks for sliders/bars ([#203](https://github.com/prankstr/vibepanel/issues/203)) ([1d657fd](https://github.com/prankstr/vibepanel/commit/1d657fd8615d62ed723a6a70a3930095dc2e3c94))
* **tray:** improve icon theming and contrast ([#198](https://github.com/prankstr/vibepanel/issues/198)) ([c8ea9f5](https://github.com/prankstr/vibepanel/commit/c8ea9f5a3403d47eab7bd8b6129712a6f458b844))
* use current config for monitor resync ([e10b081](https://github.com/prankstr/vibepanel/commit/e10b081b24ee98d8697e99bcbd125e3c52308ae2))


### Performance Improvements

* **memory:** limit glibc retention for large allocations ([#188](https://github.com/prankstr/vibepanel/issues/188)) ([876f8c9](https://github.com/prankstr/vibepanel/commit/876f8c938d097a732d0377e861913c0e792d5cde))
* **popovers:** avoid per-frame surface resizes ([#200](https://github.com/prankstr/vibepanel/issues/200)) ([7c5c806](https://github.com/prankstr/vibepanel/commit/7c5c806a75b3664cd78dbdbd12b7f76f7d03ba83))

## [0.15.0](https://github.com/prankstr/vibepanel/compare/v0.14.1...v0.15.0) (2026-06-07)


### ⚠ BREAKING CHANGES

* **theme:** clean up CSS variables ([#162](https://github.com/prankstr/vibepanel/issues/162))

### Features

* **audio:** add overdrive setting to raise volume limits ([#123](https://github.com/prankstr/vibepanel/issues/123)) ([99c2d14](https://github.com/prankstr/vibepanel/commit/99c2d1440d4ba90e8e8699478024646e3fae5284))
* **bar:** add left and right positions and scope creep ([#126](https://github.com/prankstr/vibepanel/issues/126)) ([504f8c2](https://github.com/prankstr/vibepanel/commit/504f8c2993837f1fa9ac186ce2a7de03227164b5))
* **cpu:** add format option to match gpu/mem and show temp ([#140](https://github.com/prankstr/vibepanel/issues/140)) ([6a99fac](https://github.com/prankstr/vibepanel/commit/6a99fac57a6432ae34616b8df4d339ada0632d7b))
* **custom:** support Waybar JSON format and streaming mode ([#144](https://github.com/prankstr/vibepanel/issues/144)) ([b612e83](https://github.com/prankstr/vibepanel/commit/b612e830ea6026892a8794c2c36a633e4fe93257))
* **mango:** migrate to new independant json ipc ([#150](https://github.com/prankstr/vibepanel/issues/150)) ([d9fe245](https://github.com/prankstr/vibepanel/commit/d9fe2459bddd0d01fe9e7ac14eab6ff75426ff3a))
* **mango:** show overview as a single workspace in workspace widget ([#141](https://github.com/prankstr/vibepanel/issues/141)) ([1c05526](https://github.com/prankstr/vibepanel/commit/1c055266efc118ec16d3a1604a0f3af7343ea08f))
* **mango:** support taskbar windows ([#151](https://github.com/prankstr/vibepanel/issues/151)) ([a632965](https://github.com/prankstr/vibepanel/commit/a632965a7be17210efde46bf3fe4277e42deece5))
* **notifications:** add configurable notificiations toast position ([#146](https://github.com/prankstr/vibepanel/issues/146)) ([ad3ebe8](https://github.com/prankstr/vibepanel/commit/ad3ebe8bb2cda88c4f6668ce4cb65aeabb2b6733))
* **quick_settings:** add options to override commands for power actions ([#156](https://github.com/prankstr/vibepanel/issues/156)) ([d471384](https://github.com/prankstr/vibepanel/commit/d471384090c40107bf1eaa2ae2884f5780858e8a))
* set font scale from toml and widget scoped vars ([#153](https://github.com/prankstr/vibepanel/issues/153)) ([9bde4dc](https://github.com/prankstr/vibepanel/commit/9bde4dc3b8d4375bcec377dea76fd4edc879b24f))
* **taskbar:** add numeric workspace indicators ([#152](https://github.com/prankstr/vibepanel/issues/152)) ([d048768](https://github.com/prankstr/vibepanel/commit/d04876847f84edfab4a7b44d7e1ce178db75df2b))
* **taskbar:** add option to toggle scratchpad inclusion ([c4482e5](https://github.com/prankstr/vibepanel/commit/c4482e5baddec4bf0f5d152e4e80556a224ec755))
* **theme:** add option to make scheme follow gtk in auto mode ([#148](https://github.com/prankstr/vibepanel/issues/148)) ([a690ddb](https://github.com/prankstr/vibepanel/commit/a690ddb2cfcf9fd87b39bbfd412de64c4dd5f7a0))
* **widgets:** add weather widget and popover([#159](https://github.com/prankstr/vibepanel/issues/159)) ([8ec9707](https://github.com/prankstr/vibepanel/commit/8ec9707c3e96c0f1bcc4e14231ac307de41dce34))
* **widgets:** make the space between widgets and screen edge clickable ([a2175cb](https://github.com/prankstr/vibepanel/commit/a2175cbc3190fb1a448dcf25e01d5c00d6a25dc4))


### Bug Fixes

* **bar:** include padding in islands-mode exclusive zone and hot reload ([4cc7e01](https://github.com/prankstr/vibepanel/commit/4cc7e0178d7dc16c9409e895b4ab0727ea6c0b46))
* **clock:** resume immediately after sleep, sleepwatcher service ([956a30b](https://github.com/prankstr/vibepanel/commit/956a30b6d13a0f9d444a62b3f97865ccec88f926))
* **gpu:** ioctl based detection of dedicated/integrated amd gpus ([#160](https://github.com/prankstr/vibepanel/issues/160)) ([22e53ed](https://github.com/prankstr/vibepanel/commit/22e53edca181abf0384e2fc271bfc82fe9099a6d))
* **hyprland:** prefer the new lua dispatch syntax ([#149](https://github.com/prankstr/vibepanel/issues/149)) ([e69dc59](https://github.com/prankstr/vibepanel/commit/e69dc59d5cba858834b8bf20f8bbe76fc4127fa7))
* **media:** vertical styling and lifecycle bug ([6cc334d](https://github.com/prankstr/vibepanel/commit/6cc334de80d51e2a4083a4d0d9215f8c4a3c79b3))
* **notifications:** adjust wiget icon margon ([9ed4f2c](https://github.com/prankstr/vibepanel/commit/9ed4f2cf492c29c62a022be86b8dc896deced742))
* **quick_settings:** correctly closes on vpn connect again ([d344bed](https://github.com/prankstr/vibepanel/commit/d344bed87496e81f4e55a43cac56f44feffa82dd))
* show urgent windows in workspace and taskbar widgets ([11b14c2](https://github.com/prankstr/vibepanel/commit/11b14c25a32153ae3088047d84dcd94cb6b75c6d))
* **taskbar:** do not show scratchpad clients for mango ([9b6ccb4](https://github.com/prankstr/vibepanel/commit/9b6ccb425aad42466bae1aa885855977c96fde92))
* **theme:** adjust spacing for gtk icons in vertical bar mode ([52b324f](https://github.com/prankstr/vibepanel/commit/52b324fbf02cde4090bf082cbec5578a6ac5d7b9))
* **theme:** prevent background bleed around outline with rounded corners ([27912f7](https://github.com/prankstr/vibepanel/commit/27912f768e2f1ef60db7b8a21a08a4f5f4d9fe10))
* **theme:** respect state colors in auto mode ([fa95f5f](https://github.com/prankstr/vibepanel/commit/fa95f5f30ffea4a90e099bf0ee702e73ad2469d4))
* **widgets:** apply scoped content spacing variables ([a68d930](https://github.com/prankstr/vibepanel/commit/a68d930c39dbcfbdfa5dc581d1b8cea3db46b381))
* **widgets:** spacers can be in merge groups and gets a background ([#127](https://github.com/prankstr/vibepanel/issues/127)) ([ac66fc8](https://github.com/prankstr/vibepanel/commit/ac66fc8355554ce4b0fc6b0a098164abde4a3af5))
* **workspaces:** correctly clear urgent status for hyprland workspaces ([0e51429](https://github.com/prankstr/vibepanel/commit/0e514298c785517986f2fe525163d4c6b954731d))


### Code Refactoring

* **theme:** clean up CSS variables ([#162](https://github.com/prankstr/vibepanel/issues/162)) ([5cfc297](https://github.com/prankstr/vibepanel/commit/5cfc2975893a44ad5b4d568ebf78347c35d34970))

## [0.14.1](https://github.com/prankstr/vibepanel/compare/v0.14.0...v0.14.1) (2026-05-05)


### Bug Fixes

* **notifications:** toasts use same background as popovers instead of widgets ([e0d3d29](https://github.com/prankstr/vibepanel/commit/e0d3d29869d91d9126808cb3ca897bc7b3a0aa90))
* **ui:** use popover opacity for floating overlays ([#122](https://github.com/prankstr/vibepanel/issues/122)) ([04d4679](https://github.com/prankstr/vibepanel/commit/04d4679536729ef6bada4c98f4785baa76c41494))
* **widgets:** improve popover animation when using outline [#120](https://github.com/prankstr/vibepanel/issues/120)) ([f81d915](https://github.com/prankstr/vibepanel/commit/f81d9159341ab1e958d3f51f6bf428f485c7db6e))

## [0.14.0](https://github.com/prankstr/vibepanel/compare/v0.13.0...v0.14.0) (2026-05-02)


### Features

* **blur:** add wayland ext-background-effect blur support ([#107](https://github.com/prankstr/vibepanel/issues/107)) ([3348828](https://github.com/prankstr/vibepanel/commit/3348828a23b0f038d0d7b0c904fe42387ca0a26f))
* **osd:** add optional value label ([#114](https://github.com/prankstr/vibepanel/issues/114)) ([dfd0d08](https://github.com/prankstr/vibepanel/commit/dfd0d08d9739e61ecac027574f36c73acd666e6e))
* **taskbar:** add taskbar widget with clickable window buttons ([#96](https://github.com/prankstr/vibepanel/issues/96)) ([9accd0c](https://github.com/prankstr/vibepanel/commit/9accd0c9dbde77c9759c05365d9b32a8784ea253))
* **theme:** add contrast detection for image based icons ([#103](https://github.com/prankstr/vibepanel/issues/103)) ([d31568d](https://github.com/prankstr/vibepanel/commit/d31568d942182e8aa7d70e3a7f9e1f7bf8822f67))
* **theme:** add outline support for bar, widgets and surfaces ([#118](https://github.com/prankstr/vibepanel/issues/118)) ([c67f6e1](https://github.com/prankstr/vibepanel/commit/c67f6e13108a09ac5af5ee2f552bff1bb7e762f0))
* **theme:** add popover polarity override for hybrid light/dark themes ([f3f8b33](https://github.com/prankstr/vibepanel/commit/f3f8b33190f581b54c65cc117a438b1310c74807)), closes [#63](https://github.com/prankstr/vibepanel/issues/63)
* **theme:** add semantic hover variables ([#110](https://github.com/prankstr/vibepanel/issues/110)) ([4b865d9](https://github.com/prankstr/vibepanel/commit/4b865d9cce0af6e74681673b5487859911db5735))
* **theme:** derive scheme from wallpaper luminance in auto mode ([#105](https://github.com/prankstr/vibepanel/issues/105)) ([baf4a59](https://github.com/prankstr/vibepanel/commit/baf4a593f229ee7a47559100a0957b9e95194b1d))
* **theme:** dynamic material theming from wallpaper ([#98](https://github.com/prankstr/vibepanel/issues/98)) ([a8edc92](https://github.com/prankstr/vibepanel/commit/a8edc92515f123bb71ef5273562d4e08bb01b402))
* **wallpaper:** support hyprpaper wallpaper detection via hyprwire ([#106](https://github.com/prankstr/vibepanel/issues/106)) ([ee4f7ad](https://github.com/prankstr/vibepanel/commit/ee4f7ad3d06b1ed90876a13b4ec2656a1670838e))
* **workspaces:** hyprland named workspaces and new config options ([#113](https://github.com/prankstr/vibepanel/issues/113)) ([982f924](https://github.com/prankstr/vibepanel/commit/982f9248ebc5dcd5472407ad1ec1becde38216d3))


### Bug Fixes

* **lint:** satisfy clippy 1.95 ([c19bb64](https://github.com/prankstr/vibepanel/commit/c19bb64ee8c90fd4d134160ea895e31e16dc7154))
* **media:** use GestureDrag threshold to prevent hijacking clicks for popout ([68d9e31](https://github.com/prankstr/vibepanel/commit/68d9e31951b077be293b1f9b18bfc14bf95fe632))
* **nix:** add host lib paths for GPU driver discovery ([f0d9f04](https://github.com/prankstr/vibepanel/commit/f0d9f04991940965f9ea6dab74c773af1bf3807a))
* **notifications:** correctly disconnect callback to avoid multiple toasts ([#116](https://github.com/prankstr/vibepanel/issues/116)) ([e52d414](https://github.com/prankstr/vibepanel/commit/e52d414d7509a0133a47edf88bb83aa4ee1ab29c))
* **notifications:** fix various notification bugs [#115](https://github.com/prankstr/vibepanel/issues/115)) ([a841cd2](https://github.com/prankstr/vibepanel/commit/a841cd2c71a51ff8fce3b291ca541ca3bc0537e2)), closes [#112](https://github.com/prankstr/vibepanel/issues/112)
* **notifications:** honor transient hint ([a841cd2](https://github.com/prankstr/vibepanel/commit/a841cd2c71a51ff8fce3b291ca541ca3bc0537e2))
* **notifications:** preserve newlines in popover body ([a841cd2](https://github.com/prankstr/vibepanel/commit/a841cd2c71a51ff8fce3b291ca541ca3bc0537e2))
* **notifications:** refresh toast in place when notification is replaced ([a841cd2](https://github.com/prankstr/vibepanel/commit/a841cd2c71a51ff8fce3b291ca541ca3bc0537e2))
* **theme:** allow accent override in the new auto mode ([c2503fc](https://github.com/prankstr/vibepanel/commit/c2503fc6c505fc98b519fef3f7f0ddcc9bd7e9b2))
* **theme:** hot-reload even when style.css is a symlink ([#101](https://github.com/prankstr/vibepanel/issues/101)) ([b3f0bf3](https://github.com/prankstr/vibepanel/commit/b3f0bf36f81718763e08eccb3651c0f4d334d510))
* **theme:** make color match matugen more closely with chroma filter ([ef24b4c](https://github.com/prankstr/vibepanel/commit/ef24b4c69495f4425ff60c8473a8e51b6f3e27d9))
* **theme:** use foreground color when setting accent to "none" ([da3cd37](https://github.com/prankstr/vibepanel/commit/da3cd37f749ba22172c8bec4c70413ce2341a492))
* **widgets:** focus ring applies to cards in QS when using keyboard nav ([3c05bfa](https://github.com/prankstr/vibepanel/commit/3c05bfaca621eea196521c0bcb84ed823271a75a))

## [0.13.0](https://github.com/prankstr/vibepanel/compare/v0.12.1...v0.13.0) (2026-04-01)


### Features

* **bar/widgets:** toggle bar and popover with the cli ([#87](https://github.com/prankstr/vibepanel/issues/87)) ([2c35adb](https://github.com/prankstr/vibepanel/commit/2c35adba8e84abbc0f2fbd10e6d416ef05164f06))
* **custom:** add image field to load images from file ([e53cd82](https://github.com/prankstr/vibepanel/commit/e53cd82aecf799cff9157621701a5a2e80c03a82))
* **media:** add override setting for art radius ([#85](https://github.com/prankstr/vibepanel/issues/85)) ([ddb84ea](https://github.com/prankstr/vibepanel/commit/ddb84eaacfb770717dc1ede851590bc2c35ad535))
* **widget:** release first version of gpu widget for amd and nvidia([#77](https://github.com/prankstr/vibepanel/issues/77)) ([c189ab2](https://github.com/prankstr/vibepanel/commit/c189ab2c6d8e81114fc7d6783e5f3324910f84b9))
* **widgets:** add override setting for popover opacity ([16f2ba7](https://github.com/prankstr/vibepanel/commit/16f2ba79e8c288b5616f7fb9a42338089763ec65))
* **widgets:** add standalone bar widget to show network_speed ([#79](https://github.com/prankstr/vibepanel/issues/79)) ([b5b7b06](https://github.com/prankstr/vibepanel/commit/b5b7b067df05a97cbeddaa2f4b8b10990fffb63e))
* **widgets:** keyboard layout widget with layout cycling on click ([#91](https://github.com/prankstr/vibepanel/issues/91)) ([e48f6e2](https://github.com/prankstr/vibepanel/commit/e48f6e294d2dc28448b8a13118c6328ff36eee8f))
* **widgets:** merge button for groups with widgets that share popover ([#86](https://github.com/prankstr/vibepanel/issues/86)) ([1572899](https://github.com/prankstr/vibepanel/commit/15728997fb9ec475e7a5adf169aee175d56dec44))


### Bug Fixes

* **css:** move user-facing classes to styled surfaces ([#95](https://github.com/prankstr/vibepanel/issues/95)) ([3a59b06](https://github.com/prankstr/vibepanel/commit/3a59b06fc93357d9586d8d0323637d95c10d87f3))
* **media:** max_chars 0 now takes up unlimited space ([48a05e6](https://github.com/prankstr/vibepanel/commit/48a05e678d5344d0a56d7e628b3d6ef47a512dc7)), closes [#81](https://github.com/prankstr/vibepanel/issues/81)
* **media:** remove dead popover padding override and adjust popout icon ([c9495e6](https://github.com/prankstr/vibepanel/commit/c9495e61ee42c69bfb12b15c59aed9d939c2a873))
* **niri:** open popover on correct screen when using cli ([622316d](https://github.com/prankstr/vibepanel/commit/622316d97cfe61a45ad61afc6f95d360ace37a91))
* **quick_settings:** prevent password field from disappearing mid input ([70d5cc6](https://github.com/prankstr/vibepanel/commit/70d5cc6f6fafa4093827c7e6bef240eed8450d15))
* rework popover animations and lifecycle to avoid gtk memory leak  ([#84](https://github.com/prankstr/vibepanel/issues/84)) ([e57fe57](https://github.com/prankstr/vibepanel/commit/e57fe57accca964c834d623773197215046deca9))
* **system:** align cpu usage bars ([b85a062](https://github.com/prankstr/vibepanel/commit/b85a0625d444fc08ff3ed0aa4be76cb871138cf4))
* **theme:** disable hyprlands on animations as they interfere with ours ([#89](https://github.com/prankstr/vibepanel/issues/89)) ([b85a062](https://github.com/prankstr/vibepanel/commit/b85a0625d444fc08ff3ed0aa4be76cb871138cf4))
* **theme:** disable revealer animation when theme.animations is disabled ([#75](https://github.com/prankstr/vibepanel/issues/75)) ([3636c3e](https://github.com/prankstr/vibepanel/commit/3636c3e10556e100a4a045763939199fe36ac530))
* **theme:** use GTK theme colors for fonts in gtk mode ([#94](https://github.com/prankstr/vibepanel/issues/94)) ([c411790](https://github.com/prankstr/vibepanel/commit/c411790f07757093247abd112320c41d696bb9b5))
* **tray:** properly show icons that use absolute file path ([ce13f36](https://github.com/prankstr/vibepanel/commit/ce13f36e30462d6bdd785a1d79db92d906275518))
* **widgets:** click targets for bar widget ignore border radius ([a62f479](https://github.com/prankstr/vibepanel/commit/a62f479d9550e2d0d40daff573bcc6f3bdc8ea87))
* **widgets:** focus ring uses correct accent color in every theme mode ([0c8762a](https://github.com/prankstr/vibepanel/commit/0c8762acf85eead8df8d43dc36494ee40368540a))
* **widgets:** rename quick setting layer shell namespace for consistency ([660649d](https://github.com/prankstr/vibepanel/commit/660649d231e2fd4886b83629c08431702d43a512))

## [0.12.1](https://github.com/prankstr/vibepanel/compare/v0.12.0...v0.12.1) (2026-03-15)


### Features

* **theme:** add config option to toggle shadows ([973808d](https://github.com/prankstr/vibepanel/commit/973808da2d3ba5e56056e37632b9c0b449041e69))


### Bug Fixes

* set layer shell names on all surfaces ([2661815](https://github.com/prankstr/vibepanel/commit/266181502b13fa8fed230fed092fbb3a126f42c3))
* **widgets:** correct hover background color for widget groups ([ea59f78](https://github.com/prankstr/vibepanel/commit/ea59f786b913e26229901e2dff84e369687b0f94))
* **widgets:** fix sharp-corner flash on widget-group hover transition ([01e8ad1](https://github.com/prankstr/vibepanel/commit/01e8ad119fc66cbe5285d8e80a03ce74204a8887))
* **widgets:** make popovers follow highest opacity ([9d6e5af](https://github.com/prankstr/vibepanel/commit/9d6e5afa23c6a91eb0c74c7a6a495ab4a5cd0d9c))
* **widgets:** restore correct padding for widget groups ([dc1dd67](https://github.com/prankstr/vibepanel/commit/dc1dd673e737d5d71eda13bd05109bbae611fbc9)), closes [#68](https://github.com/prankstr/vibepanel/issues/68)


### Miscellaneous

* **ci:** auto-update Cargo.lock on release PR ([d382609](https://github.com/prankstr/vibepanel/commit/d3826095704049bc7a777ba721dc4e6248cf1864))

## [0.12.0](https://github.com/prankstr/vibepanel/compare/v0.11.0...v0.12.0) (2026-03-13)


### Features

* add config options for animations, ripple and media visualizer ([8a9f7a0](https://github.com/prankstr/vibepanel/commit/8a9f7a02265e0bac117f3282378c3694c0984d62))
* **calendar:** New look with an additional today button ([74010e9](https://github.com/prankstr/vibepanel/commit/74010e9fb5d329b31ae1b47e71ce57c9e58f1e5d)), closes [#62](https://github.com/prankstr/vibepanel/issues/62)
* **media:** add visualizer to popover and bar widget ([7bf0cfb](https://github.com/prankstr/vibepanel/commit/7bf0cfb1fad6ef097105055e5a25ef788a02762e))
* **notifications:** add hover background and ripple to action buttons ([0158172](https://github.com/prankstr/vibepanel/commit/0158172e8733c34db7d7e27bcc332c56da89c113))
* **quick-settings:** rotate hamburger icon when menu is open ([53769ab](https://github.com/prankstr/vibepanel/commit/53769ab3032b413637a1b9c19984c70fdc49edfd))
* **theme:** adapt accent hover to bright and dark accent colors ([064c433](https://github.com/prankstr/vibepanel/commit/064c433b3cf1cd0a39d55f295c354915150e83fe))
* **widgets:** add animations for popover open and close ([f3a6b76](https://github.com/prankstr/vibepanel/commit/f3a6b760d452fcdc232e3c696cdeaa66a2c35624))
* **widgets:** add ripple effect and hover to workspace indicators ([18a0744](https://github.com/prankstr/vibepanel/commit/18a0744b9b5b7b8fc247bfe9f8f4d979bf3c09ef))
* **widgets:** add ripple effect on button press ([0bddab1](https://github.com/prankstr/vibepanel/commit/0bddab1479ed5afc95d10940af78edca141c6a89))
* **widgets:** subtly fade hover backgrounds in and out ([1932cbd](https://github.com/prankstr/vibepanel/commit/1932cbdaf9f1bd0fedadb92cae7536bbf4da282f))
* **workspaces:** animate named workspaces and prevent widget resize ([2b7e476](https://github.com/prankstr/vibepanel/commit/2b7e476adc5a8201e847a10477d9c51c1ac09f97))


### Bug Fixes

* **battery:** hide power profile section when power-profiles-daemon is unavailable ([1e395fb](https://github.com/prankstr/vibepanel/commit/1e395fb81cf7d594fb97fde2d07d1463a4bfbbc3)), closes [#61](https://github.com/prankstr/vibepanel/issues/61)
* **buttons:** restore label padding on accent and card buttons ([cfa7890](https://github.com/prankstr/vibepanel/commit/cfa7890f07f1e9b49037026e44207fe5a3a479de))
* **calendar:** prevent nav buttons from jumping when switching months ([bd04a91](https://github.com/prankstr/vibepanel/commit/bd04a91ec08e96816fbbe10ade07b58e45e92f16))
* **media:** clear stale album art when player change with no art ([2f1f7c1](https://github.com/prankstr/vibepanel/commit/2f1f7c1ffcf949945b6d724ab18ddce5565e36e2)), closes [#64](https://github.com/prankstr/vibepanel/issues/64)
* **media:** gray out prev/next when player doesn't support it ([aea9d70](https://github.com/prankstr/vibepanel/commit/aea9d7099ec4b38162047b0a60c9931cde33b75d))
* **media:** no scrolling label even when it fits, race condition fix ([684afa8](https://github.com/prankstr/vibepanel/commit/684afa81348418e52364091ba096bae772cff4d8))
* **notifications:** smooth in-place dismiss animation and dynamic popover height ([982e9d9](https://github.com/prankstr/vibepanel/commit/982e9d9a94a80f462ba2871276f579e68713695c))
* **osd:** improve proportions for container and icon size ([b7e9241](https://github.com/prankstr/vibepanel/commit/b7e92410f519de681cb9bb210f702b6e25bbd3fd))
* **quick_settings:** add hover background to power card ([e40aeda](https://github.com/prankstr/vibepanel/commit/e40aedae750463240fd4d546818156ea760b9835))
* **system:** adjust hover background and chevron position for core label ([55fc395](https://github.com/prankstr/vibepanel/commit/55fc395b097ba6bca54dbfc76732aa2376500db1))
* **tooltip:** improve contrast when rendered over popover surfaces ([b1584e6](https://github.com/prankstr/vibepanel/commit/b1584e61f53ed05c186e64d3306f321b707fbe7b))
* **tooltips:** cancel and hide non-gtk tooltips when clicking ([69cdc22](https://github.com/prankstr/vibepanel/commit/69cdc2256e72a9bbbc35269a6fe7966d59d855b2))
* **widgets:** open popovers on press instead of release ([eda7558](https://github.com/prankstr/vibepanel/commit/eda75588bacf4ba276fe5e490c1daf9451d46cd2))
* **workspaces:** no workspace widget jitter on switch with number labels ([2a734fc](https://github.com/prankstr/vibepanel/commit/2a734fca99526b650d2bfcc833f0c75242125ba6))

## [0.11.0](https://github.com/prankstr/vibepanel/compare/v0.10.0...v0.11.0) (2026-03-03)


### Features

* **widgets:** add configurable right-click and middle-click handlers ([d051846](https://github.com/prankstr/vibepanel/commit/d051846682ffe2921742f04b954604a8aa9ea3b0))
* **widgets:** add custom widget ([#58](https://github.com/prankstr/vibepanel/issues/58)) ([1673ac3](https://github.com/prankstr/vibepanel/commit/1673ac39afa35bc74ab19ff775ee8b5cfb708de6))
* **widgets:** add show_if conditional visibility with optional polling ([275d895](https://github.com/prankstr/vibepanel/commit/275d89513f331ab08402d2d3eeb72a5c96d080b4))


### Bug Fixes

* **icons:** material icons no longer turn to text after font updates ([571fe36](https://github.com/prankstr/vibepanel/commit/571fe368dce267b13c9286dbd77d35739be6cfc3))
* **widgets:** make show_if fully async and debounce monitor hotplug ([125dc3d](https://github.com/prankstr/vibepanel/commit/125dc3d9e0cfdd1d3a2a778fedc41cec8379b3ff))

## [0.10.0](https://github.com/prankstr/vibepanel/compare/v0.9.0...v0.10.0) (2026-02-27)


### Features

* **bar:** configurable bottom or top(default) position ([#55](https://github.com/prankstr/vibepanel/issues/55)) ([2699625](https://github.com/prankstr/vibepanel/commit/26996259c4cb63bfd6921810cf326d63033bbd02))
* **compositors:** add Sway support for workspaces and window title ([#56](https://github.com/prankstr/vibepanel/issues/56)) ([d3e50c2](https://github.com/prankstr/vibepanel/commit/d3e50c2d01c8bb93b70e4e6fdcfec995d3ac2d61))
* **vpn:** implement NM SecretAgent for VPN password prompts ([#52](https://github.com/prankstr/vibepanel/issues/52)) ([24a1e31](https://github.com/prankstr/vibepanel/commit/24a1e31fb3aac2af8726eb20c6b0db04e3f6db63))
* **workspaces:** support custom CSS for animated workspace indicators ([f4a6423](https://github.com/prankstr/vibepanel/commit/f4a6423030bc6137608058dd1d0b535aef572754))


### Bug Fixes

* **media:** debounce hide and album art to prevent flicker ([#54](https://github.com/prankstr/vibepanel/issues/54)) ([ad5b78d](https://github.com/prankstr/vibepanel/commit/ad5b78d16ac4d0c54e6a2a78031264457dc1a5e3))
* **media:** freeze the scrolling title when music pauses ([923c8e3](https://github.com/prankstr/vibepanel/commit/923c8e3e1dfc90e0a98c9fac7a54d4bd36924b44))
* **network:** prevent permanent WiFi spinner on disconnected startup ([8150e0c](https://github.com/prankstr/vibepanel/commit/8150e0cf077055ab9f9f9dc1636c1d3edf4cb260))
* **niri:** correct workspace indicator removal animation ([a604a57](https://github.com/prankstr/vibepanel/commit/a604a5728a4dbbc787cdc2348fbce39efa09bb8f))
* **updates:** dont attempt to check for updates when offline ([93cb430](https://github.com/prankstr/vibepanel/commit/93cb430d60eb6ec4c228ccb2c80d3f247d48957a))
* **vpn:** use logical icon name for auth dialog expand arrow ([402926b](https://github.com/prankstr/vibepanel/commit/402926b411f9344ea8f3a233ef9f76fb7615c751))
* **workspaces:** update niri workspace re-order immediately ([#53](https://github.com/prankstr/vibepanel/issues/53)) ([acaf6ae](https://github.com/prankstr/vibepanel/commit/acaf6aeae6b99f96a1284a19aa09bba139c6ea20))


### Performance Improvements

* subset Material Symbols font to used icons only ([03ff5dd](https://github.com/prankstr/vibepanel/commit/03ff5dde1ec7ae3a7a57b1b09fb4798ab9fce3a5))

## [0.9.0](https://github.com/prankstr/vibepanel/compare/v0.8.0...v0.9.0) (2026-02-18)


### ⚠ BREAKING CHANGES

* **ipc:** `vibepanel inhibit <command>` removed. Use `vibepanel inhibit toggle` to toggle the running panel's inhibitor, or `systemd-inhibit` for command-scoped inhibition.
* **quick_settings:** the quick_settings config key `wifi` has been renamed to `network`

### Features

* **ipc:** generalize IPC beyond OSD, migrate inhibitor to logind ([f7ac749](https://github.com/prankstr/vibepanel/commit/f7ac749b6a5a971d757c28c43f0038762b906a74))
* **network:** show WiFi connecting spinner from NM device state ([8015405](https://github.com/prankstr/vibepanel/commit/8015405588e50c30ec440a0a0fc85a746573fd30))
* **quick_settings:** add support for mobile networks in network card ([#47](https://github.com/prankstr/vibepanel/issues/47)) ([8015405](https://github.com/prankstr/vibepanel/commit/8015405588e50c30ec440a0a0fc85a746573fd30))
* **quick_settings:** dynamic brightness icon ([#46](https://github.com/prankstr/vibepanel/issues/46)) ([2f3178c](https://github.com/prankstr/vibepanel/commit/2f3178caa956d5eeff434f26056edb15ac0da7ff))
* **quick_settings:** rename wifi setting to network ([8015405](https://github.com/prankstr/vibepanel/commit/8015405588e50c30ec440a0a0fc85a746573fd30))
* **updates:** add Flatpak support for package updates ([#49](https://github.com/prankstr/vibepanel/issues/49)) ([dc358bb](https://github.com/prankstr/vibepanel/commit/dc358bb89b616a34d66cfd71c90927c5c3438992))
* **updates:** show real-time progress during update checks, ui tweaks ([5db505d](https://github.com/prankstr/vibepanel/commit/5db505d85fa6bc7a12fde2ff7107376a6e56510a))
* **workspaces:** animate indicator additions and removals ([#48](https://github.com/prankstr/vibepanel/issues/48)) ([f126cce](https://github.com/prankstr/vibepanel/commit/f126ccec11d678d5b3927caa9541abbbabc1e563))
* **workspaces:** animated and proportionally sized workspace indicators ([bdef925](https://github.com/prankstr/vibepanel/commit/bdef9254c25d55901ee8e52b8e61421a8e3aec11))


### Bug Fixes

* **icons:** fix icon names in widgets and broken GTK mappings ([cbe4186](https://github.com/prankstr/vibepanel/commit/cbe41862e4fbe6f08a168ff6d4d4fe4c86f54404))
* **services:** migrate 11 services to CallbackId pattern for deterministic cleanup ([9d02580](https://github.com/prankstr/vibepanel/commit/9d02580b5fca8d896a298f6d45897ad73f6d332b))
* **vpn:** ensure password prompts get keyboard focus from quick toggle ([df82ed7](https://github.com/prankstr/vibepanel/commit/df82ed7bb2c1ee911d0b85fab8fef6ed44309a23))
* **window_title:** preserve original delimiters in title ([#50](https://github.com/prankstr/vibepanel/issues/50)) ([67762f9](https://github.com/prankstr/vibepanel/commit/67762f935be7a4a2f89273f6c1d8c70896b60602))

## [0.8.0](https://github.com/prankstr/vibepanel/compare/v0.7.0...v0.8.0) (2026-02-10)


### Features

* **quick_settings:** support volume adjust with mouse scroll while hovering ([#44](https://github.com/prankstr/vibepanel/issues/44)) ([25fca05](https://github.com/prankstr/vibepanel/commit/25fca050106f0a599621e277dbf89bf0eb0d1911))
* **tooltip:** update visible tooltip text live when content changes ([8e4b246](https://github.com/prankstr/vibepanel/commit/8e4b2460a63db3d7b95caa0dc33faa3cdf20ad55))
* **wifi:** add iwd backend and wifi service abstraction ([#42](https://github.com/prankstr/vibepanel/issues/42)) ([e37db6c](https://github.com/prankstr/vibepanel/commit/e37db6c6b2abdc1990cb31a14d583309b9254cce))


### Bug Fixes

* **media:** media popover offset bug ([#37](https://github.com/prankstr/vibepanel/issues/37)) ([c656a7c](https://github.com/prankstr/vibepanel/commit/c656a7c757ecd5939d20719f6a228aca2d96b7f2))
* **quick_settings:** correct icon and subtitle when network manager is unavailable ([26b933d](https://github.com/prankstr/vibepanel/commit/26b933da0b468a5f869a13a566a6427750666c6e))
* **vpn:** refresh signal subscriptions after sleep resume ([884093a](https://github.com/prankstr/vibepanel/commit/884093aaed3002be1573f271141ce438fc31542f))
* **widgets:** cancel and hide tooltips when clicking widgets ([#43](https://github.com/prankstr/vibepanel/issues/43)) ([c0dbff2](https://github.com/prankstr/vibepanel/commit/c0dbff2cb4e81b7d21e3656002d9e3f046770de5))

## [0.7.0](https://github.com/prankstr/vibepanel/compare/v0.6.4...v0.7.0) (2026-02-01)


### Features

* add shadow to popovers and menus ([67d8945](https://github.com/prankstr/vibepanel/commit/67d8945b25d5b79f895ea69077a17ccfc7a60e15))
* **bar:** add padding config for vertical widget breathing room ([f701eda](https://github.com/prankstr/vibepanel/commit/f701eda512bcf9671bcecc5d32cacd7ae18ca781))
* **bar:** widgets now get a hover background in the bar, handles groups ([f41d296](https://github.com/prankstr/vibepanel/commit/f41d2969567f134eeaaccc41f302599054592449))
* **vpn:** better support for password-protected VPN connections ([9c96e1c](https://github.com/prankstr/vibepanel/commit/9c96e1c0973f79dca571d37cf7f8f51d0c3d8fa8))
* **widgets:** migrate bar widget gtk.popovers to layer-shell surfaces ([#35](https://github.com/prankstr/vibepanel/issues/35)) ([9c96e1c](https://github.com/prankstr/vibepanel/commit/9c96e1c0973f79dca571d37cf7f8f51d0c3d8fa8))


### Bug Fixes

* **bar:** round widget hover background equally on both sides ([85b1cf1](https://github.com/prankstr/vibepanel/commit/85b1cf1763c3edbd9ba0e5297eeb4320ff16d6c5))
* **bluetooth:** dynamically discover adapter instead of hardcoding hci0 ([#36](https://github.com/prankstr/vibepanel/issues/36)) ([d3789d0](https://github.com/prankstr/vibepanel/commit/d3789d03bfe0cd5848f6cd81bb2d20c957165eb6))
* **calender:** switch month even if current day is to high ([304bc80](https://github.com/prankstr/vibepanel/commit/304bc804df51b4bec2df495e6d587a7f23d4afe6))
* **icons:** improve app icon matching with StartupWMClass ([7573f36](https://github.com/prankstr/vibepanel/commit/7573f364b2f0c53ed7ca3e6149b1bcc71e948642))
* **niri:** better per-output window title tracking ([217ba03](https://github.com/prankstr/vibepanel/commit/217ba033dc75a84709e33b709f9881ae34e28db0))
* open popovers with shadows close to widgets again ([e37119f](https://github.com/prankstr/vibepanel/commit/e37119f4b2db69c8177ccd8ad3570046a6c356a2))
* popover_offset setting now hot reloads, no restart required ([95a6ab1](https://github.com/prankstr/vibepanel/commit/95a6ab1b75ffdf37fac4f96ebb8e26debebb0c94))
* scale more elements with bar size for better density adaptation ([0f114cb](https://github.com/prankstr/vibepanel/commit/0f114cbd62663d13a827834fec5d317aac293410))
* **theme:** default to system monospace font ([3d6cdf4](https://github.com/prankstr/vibepanel/commit/3d6cdf4ad34eef35a6335cf728fb414b3d5d30ef))
* **theme:** mode gtk now uses correct accent ([f02c6ad](https://github.com/prankstr/vibepanel/commit/f02c6ad8313d8dadf86f58c1b56c4de106bc81fc))
* **tooltip:** correct tooltip position for right-anchored windows ([0299a08](https://github.com/prankstr/vibepanel/commit/0299a0861fc17367387be2dc9a4886d730f107f9))


### Miscellaneous

* release 0.7.0 ([6ab2c37](https://github.com/prankstr/vibepanel/commit/6ab2c373fc49437299b48415b7e66380013b2f50))

## [0.6.4](https://github.com/prankstr/vibepanel/compare/v0.6.3...v0.6.4) (2026-01-26)


### Features

* **bluetooth:** add pairing authentication with PIN/passkey UI ([#30](https://github.com/prankstr/vibepanel/issues/30)) ([2d166fa](https://github.com/prankstr/vibepanel/commit/2d166fafc4edecf891c2156c5e5183ce2f51432c))
* **tray:** adjust light grayscale icons for light panel backgrounds  ([2f3ba25](https://github.com/prankstr/vibepanel/commit/2f3ba25075b29c9aea584da6cd1d5c5a9729ac43))


### Bug Fixes

* **bluetooth_service:** improve pairing process by adding device trus… ([#27](https://github.com/prankstr/vibepanel/issues/27)) ([24865d8](https://github.com/prankstr/vibepanel/commit/24865d8f5bec3a1c7cfe62e3f79536c5e55f5629))
* **media:** re-poll position after track or status change ([e45e636](https://github.com/prankstr/vibepanel/commit/e45e636e06aed2efca199df180a63de9847d23b4))
* **quick_settings:** use material spinner when using material icons ([804cac4](https://github.com/prankstr/vibepanel/commit/804cac4a8fe834d2b83939c0ed0753f0fbd178a7))

## [0.6.3](https://github.com/prankstr/vibepanel/compare/v0.6.2...v0.6.3) (2026-01-24)


### Bug Fixes

* **wifi_card:** show scan button in wifi-only mode. ([98e2797](https://github.com/prankstr/vibepanel/commit/98e27979c0956129f340407b0e5dbe1c9b84521d))

## [0.6.2](https://github.com/prankstr/vibepanel/compare/v0.6.1...v0.6.2) (2026-01-24)


### Features

* **quick_settings:** add support for ethernet in the wifi(now network) card ([#23](https://github.com/prankstr/vibepanel/issues/23)) ([0f3c914](https://github.com/prankstr/vibepanel/commit/0f3c91421398a4d013af0021ea6e6571e4870909))
* **quick-settings:** unify bt disabled state and scan button with wifi ([1997149](https://github.com/prankstr/vibepanel/commit/199714974f4c62bc131d7f50934e0df5b0ee53f3))


### Bug Fixes

* **calenders:** todays date background scale with radius ([f485702](https://github.com/prankstr/vibepanel/commit/f485702c60d382e2d82efc90c91abe4ea3cee4a6))
* **quick_settings:** css adjustment to fix alignment issues ([02ba214](https://github.com/prankstr/vibepanel/commit/02ba21484a31311f60e796e6a79d3161dfed58b9))
* **quick_settings:** prevent toggle 2x-trigger on bt/vpn state changes ([7d050af](https://github.com/prankstr/vibepanel/commit/7d050af01c24f44b10556ccedafbbe4fd812ed97))
* **quick_settings:** scale audio checkboxes with radius ([37e21c5](https://github.com/prankstr/vibepanel/commit/37e21c56dbbbf9ebd93ca7a85d4d65c58dcf2a94))

## [0.6.1](https://github.com/prankstr/vibepanel/compare/v0.6.0...v0.6.1) (2026-01-22)


### Bug Fixes

* **battery:** dont use device scope for battery detection ([3fe1778](https://github.com/prankstr/vibepanel/commit/3fe1778062021c9748d72b79f5ea2f81e5caf10f))
* **media:** make album art update radius live when config changes ([6d3d890](https://github.com/prankstr/vibepanel/commit/6d3d890d2626f1825ea86ee185807f7560d6b897))
* **notifications:** batch disk operations when clearing all ([51e56ee](https://github.com/prankstr/vibepanel/commit/51e56ee45111387e6b648eedab87cfca753df091))
* **tray:** avoid flickering menus with animated tray icons ([#21](https://github.com/prankstr/vibepanel/issues/21)) ([18c5800](https://github.com/prankstr/vibepanel/commit/18c580023eb19fca11ee0d02cc14e17efed571b5))
* **widgets:** more elements scale with widget radius for choesive look ([d86b017](https://github.com/prankstr/vibepanel/commit/d86b0175f14ef84fa0d8e0d89668c2ec933e39ad))

## [0.6.0](https://github.com/prankstr/vibepanel/compare/v0.5.3...v0.6.0) (2026-01-22)


### ⚠ BREAKING CHANGES

* **config:** `notch_enabled` and `notch_width` options have been removed from [bar] config. Remove these fields and use `center = ["spacer:WIDTH"]` instead

### Features

* **widget:** MPRIS media player widget ([#20](https://github.com/prankstr/vibepanel/issues/20)) ([db2dfd2](https://github.com/prankstr/vibepanel/commit/db2dfd25c480c04b2893e0907c94d5614796800c))


### Bug Fixes

* **bar:** border radius calculation is now correct for widgets ([ff88b63](https://github.com/prankstr/vibepanel/commit/ff88b63a1830cce860daef2dac875acd9b8b47e3))
* **battery:** set available flag synchronously to prevent race condition ([541d2d6](https://github.com/prankstr/vibepanel/commit/541d2d61ba85438b1a9d74bb23be567a83483008))
* collapse nested if statement in battery service ([531d4bb](https://github.com/prankstr/vibepanel/commit/531d4bbdfb2e3fdf2a65c523778a2a16fc54fe8a))
* **theme:** use 9999px for --radius-widget when border_radius &gt;= 50 ([337b873](https://github.com/prankstr/vibepanel/commit/337b873789487511f4f7bb01c96673a9dca8c989))
* **tray:** keep tray icon large while is menu open ([#18](https://github.com/prankstr/vibepanel/issues/18)) ([8c70417](https://github.com/prankstr/vibepanel/commit/8c704170fdbf528b16f399acfbbbfe7b3dca29a8))
* **tray:** load icons from custom IconThemePath when provided ([6bf848d](https://github.com/prankstr/vibepanel/commit/6bf848d8c2f92a2005008ef08b62fde1ccafe280))
* **widget:** disable default horizontal expansion ([005d78e](https://github.com/prankstr/vibepanel/commit/005d78e7f86028b4d2df2147922c382dc178e4ad))
* **widgets:** don't use full rounding for larger elements ([ce5037a](https://github.com/prankstr/vibepanel/commit/ce5037aa09fce163d503dadb9c912c50a0413450))
* **widgets:** hide battery widget when no battery device is detected ([c58b047](https://github.com/prankstr/vibepanel/commit/c58b047b758122441c07a0960903a660687120c1))
* **widgets:** scale popover border radius with widget radius ([7903715](https://github.com/prankstr/vibepanel/commit/7903715c938daf70b6810826762fcccabd833a85))


### Code Refactoring

* **config:** remove notch mode in favor of spacer ([#19](https://github.com/prankstr/vibepanel/issues/19)) ([fb5e7fd](https://github.com/prankstr/vibepanel/commit/fb5e7fd15307e287fe39b3053688c6c3ab8ae188))

## [0.5.3](https://github.com/prankstr/vibepanel/compare/v0.5.2...v0.5.3) (2026-01-18)


### Bug Fixes

* **layout:** prioritize right section in linear alloc ([68cd50b](https://github.com/prankstr/vibepanel/commit/68cd50b9d8333e2d8e45a18b1685c2c90f7ba976))
* **quick_settings:** clearer hover effect on action buttons ([6d17e33](https://github.com/prankstr/vibepanel/commit/6d17e33e6a97f24ed013714ee17abcb0480716af))
* **quick_settings:** remove hover effect on updates card when no updates ([496501b](https://github.com/prankstr/vibepanel/commit/496501b76621d3029b49e83083a2d222e2022368))

## [0.5.2](https://github.com/prankstr/vibepanel/compare/v0.5.1...v0.5.2) (2026-01-17)


### Features

* add AUR and Copr packaging automation ([872ffc9](https://github.com/prankstr/vibepanel/commit/872ffc9878e80873a41196915635c7d46784ccdb))
* **quick_settings:** add per-row accordions and height-limited scroll ([1f7d6b4](https://github.com/prankstr/vibepanel/commit/1f7d6b4b13a9f1b007eb70a1ca7a529c5b8710ab))


### Bug Fixes

* **bar:** improve monitor hot-plug behaviour, no more flickering ([84ccd9d](https://github.com/prankstr/vibepanel/commit/84ccd9de0282bc8c36236ad486e1b99e97615bb3))
* **quick_settings:** hide brightness when unavailable ([3bbb869](https://github.com/prankstr/vibepanel/commit/3bbb869172bd0a76f2850a8aabee1ad3e0fb8c09))

## [0.5.1](https://github.com/prankstr/vibepanel/compare/v0.5.0...v0.5.1) (2026-01-16)


### Bug Fixes

* better battery icon thresholds ([ddb3277](https://github.com/prankstr/vibepanel/commit/ddb3277550d9f35a22e3adf68fb92c2b968a44d5))
* IconHandle CSS class tracking survives theme switches ([264de22](https://github.com/prankstr/vibepanel/commit/264de22cbb8c6d29ea197ec975137d69f1c0fd07))
* **readme:** identity crisis solved for now ([447d5ad](https://github.com/prankstr/vibepanel/commit/447d5adba147ed722f1d54ad8a30094262b82890))
* use Pango API for font registration instead of fontconfig FFI ([dfc7589](https://github.com/prankstr/vibepanel/commit/dfc75890191c82df56c68febaaf46e6b936c1230))

## [0.5.0](https://github.com/prankstr/vibepanel/compare/v0.4.0...v0.5.0) (2026-01-15)


### ⚠ BREAKING CHANGES

* window_title.format removed. Use template instead.
* [workspace] config section removed. Use [advanced].compositor instead.
* **css:** CSS class renamed from `.notification` to `.notifications`

### Features

* **css:** improve CSS customizability for Quick Settings and surfaces ([0a72720](https://github.com/prankstr/vibepanel/commit/0a72720a516516f5fb63fcc81de2611465ba8e23))


### Bug Fixes

* **ci:** pass tag_name to release workflow to fix GitHub Releases ([c87e024](https://github.com/prankstr/vibepanel/commit/c87e02447645899a6e511747f62345ee5de22c19))
* **css:** quick settings window inherits widget color ([0a72720](https://github.com/prankstr/vibepanel/commit/0a72720a516516f5fb63fcc81de2611465ba8e23))
* **css:** rename notification widget class to notifications ([0a72720](https://github.com/prankstr/vibepanel/commit/0a72720a516516f5fb63fcc81de2611465ba8e23))
* **css:** use CSS variable for popover background ([0a72720](https://github.com/prankstr/vibepanel/commit/0a72720a516516f5fb63fcc81de2611465ba8e23))
* **css:** use CSS variable for surface text color ([0a72720](https://github.com/prankstr/vibepanel/commit/0a72720a516516f5fb63fcc81de2611465ba8e23))
* **docs:** remove undocumented package_manager option from updates widget ([1927090](https://github.com/prankstr/vibepanel/commit/1927090dd0cf34bb8b6524344bc40ae848e4ab54))


### Code Refactoring

* move [workspace] config to [advanced].compositor ([1927090](https://github.com/prankstr/vibepanel/commit/1927090dd0cf34bb8b6524344bc40ae848e4ab54))
* remove window_title.format option ([1927090](https://github.com/prankstr/vibepanel/commit/1927090dd0cf34bb8b6524344bc40ae848e4ab54))

## [0.4.0](https://github.com/prankstr/vibepanel/compare/v0.3.0...v0.4.0) (2026-01-15)


### ⚠ BREAKING CHANGES

* Config schema has changed. The following options have moved: Section Moves

### Bug Fixes

* **workspace:** support multi-tag view in Mango/DWL workspace widget ([#11](https://github.com/prankstr/vibepanel/issues/11)) ([54f3d65](https://github.com/prankstr/vibepanel/commit/54f3d6527b6be2590093ab120c6111a49d883dcf))


### Code Refactoring

* reorganize config structure for more intuitive structure ([#9](https://github.com/prankstr/vibepanel/issues/9)) ([6c0172e](https://github.com/prankstr/vibepanel/commit/6c0172e2e7eeb11a76cf28a01ed04209b1e1fc8b))

## [0.3.0](https://github.com/prankstr/vibepanel/compare/v0.2.1...v0.3.0) (2026-01-14)


### ⚠ BREAKING CHANGES
* **config:** Section configuration has been simplified. The `center_left` and `center_right` sections have been removed. To place widgets adjacent to the notch with notch mode, use the regular left and right sections together with the new spacer widget.

### Features

* add per-widget background color configuration ([#5](https://github.com/prankstr/vibepanel/issues/5)) ([58c9be2](https://github.com/prankstr/vibepanel/commit/58c9be217bc40f669a64c04a528aedbe39df696a))
* configurable icon weight with live reload ([60c45fd](https://github.com/prankstr/vibepanel/commit/60c45fd9d84b68191386fc0b4584b6ff674cf78b))
* simplify section configuration and add spacer widget ([#7](https://github.com/prankstr/vibepanel/issues/7)) ([1fbcac2](https://github.com/prankstr/vibepanel/commit/1fbcac22754d1dfd8d7c36a00172e5e3d6826a26))


### Bug Fixes

* apply widget_opacity config to widget backgrounds ([#4](https://github.com/prankstr/vibepanel/issues/4)) ([b856257](https://github.com/prankstr/vibepanel/commit/b856257f699e99f2653d22c3ab7686e10a1a064d))
* center number labels in workspace indicator pills ([720a24a](https://github.com/prankstr/vibepanel/commit/720a24a33efddcf85205a885676f9d6d7bd70f1a))
* **ci:** use simple release type with custom jsonpath for workspace version ([2395bea](https://github.com/prankstr/vibepanel/commit/2395beaef9302cc09e83113a2e71e914d6c0f887))
* **css:** apply consistent radius to tooltips and popover menus ([5665300](https://github.com/prankstr/vibepanel/commit/56653009c8ec192aeee793e41582c094f63f096e))
* make accent text color respect dark/light mode ([2a947f3](https://github.com/prankstr/vibepanel/commit/2a947f31c869640aedf515244a2f883e136510ae))
* make tooltips slightly transparant ([bf4ce98](https://github.com/prankstr/vibepanel/commit/bf4ce98de27f02ca2aab1b46b4b80055ed5fb451))
* restore notification toast truncation and improve stacking ([#6](https://github.com/prankstr/vibepanel/issues/6)) ([e1d5f79](https://github.com/prankstr/vibepanel/commit/e1d5f791c8a3a96eed3a647b26e59e8bc07db548))
* unify group island background color ([474239a](https://github.com/prankstr/vibepanel/commit/474239a4e259333b5e763d096a8ea0c70dd11c00))

## [0.2.1] - 2025-01-07

### Fixed

- Calendar CSS syntax error causing GTK theme parser warnings

## [0.2.0] - 2025-01-07

### Added

- Support for markup in notifications, allowing rich text formatting
- Calendar week header display
- Settings option to disable calendar weeks

### Changed

- CI optimization improvements

## [0.1.1] - 2024-12-30

### Fixed

- Notification text now truncates on character boundaries instead of bytes, preventing multibyte characters (e.g., åäö) from being split
- Password input in WiFi quick settings panel
- Truncation of subtitles in toggle cards

## [0.1.0] - Initial Release

- Initial release of vibepanel
