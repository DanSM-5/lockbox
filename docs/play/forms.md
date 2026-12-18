# Google Play forms

Answers for the Play Console forms under Policy → App content. They follow from the
[privacy policy](../privacy.md): Lockbox collects nothing and has no internet permission
(D-039).

## Data safety

| Question | Answer |
|---|---|
| Does your app collect or share any of the required user data types? | **No** |
| Is all of the user data collected by your app encrypted in transit? | Not asked once the answer above is No |
| Do you provide a way for users to request that their data is deleted? | Not asked; there is no data on any server |

Notes, in case Google asks:

- The camera is used on the device only and pictures are neither stored nor sent, so it isn't
  "collection" in Play's terms (data sent off the device).
- Android's own backup to the user's Google account is run by Android, not the app, and Play
  says it doesn't count as the app collecting data.
- The key stored on the device is encrypted with the user's passphrase.

## Content rating (IARC questionnaire)

- **Category:** All other app types (a utility; not a game, not social, not news).
- Violence, sexuality, language, controlled substances, gambling: **No** to every question.
- Users can interact or exchange content with each other through the app: **No** (Share hands
  files to other apps; Lockbox itself has no messaging).
- Shares the user's location with other users: **No**.
- Allows purchases of digital goods: **No**.
- Expected rating: Everyone / PEGI 3 / ESRB Everyone.

## Other declarations

| Form | Answer |
|---|---|
| Privacy policy | <https://github.com/DanSM-5/lockbox/blob/master/docs/privacy.md> |
| Ads | **No**, the app contains no ads |
| App access | **All functionality is available without special access** (no login) |
| Target audience | **13 and over**: tick 13–15, 16–17 and 18 and over (D-041). No under-13 group, so the Families policy doesn't apply; the Everyone content rating still lets anyone install it. |
| News app | **No** |
| Health app | **No** |
| Financial features | **None** |
| Government app | **No** |
| Government ID / COVID-19 / Data deletion | Not applicable |
| Permissions: Camera | Scanning key QR codes, on the device only |
| Foreground service, exact alarms, all-files access | Not used |
