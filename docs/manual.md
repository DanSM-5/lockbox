# Lockbox user manual

Lockbox puts files and folders into **one locked (encrypted) file**, and gets them back out.
Only the people you choose can open a locked file. Your original files are never changed or
deleted.

- [Quick start](#quick-start)
- [Your key](#your-key)
- [Sharing keys with QR codes](#sharing-keys-with-qr-codes)
- [Locking files](#locking-files)
- [Unlocking a file](#unlocking-a-file)
- [The family recovery key](#the-family-recovery-key)
- [Passphrases](#passphrases)
- [Compression](#compression)
- [Settings](#settings)
- [Opening files without Lockbox](#opening-files-without-lockbox)
- [Questions and problems](#questions-and-problems)

## Quick start

1. Open **Keys** and choose **Create my key**. Pick a passphrase you will remember.
2. **Print the backup page** that appears next, and keep it with your important papers.
3. Under **Saved keys**, add the **family recovery key** you were given. Leave
   *Use for every new file* ticked.
4. Go to **Lock**, add files or folders, and press **Lock**. A new file ending in `.age`
   appears next to your files.
5. To get your files back, go to **Unlock**, choose the `.age` file, type your passphrase and
   press **Unlock**.

You can also **drag and drop** files onto the Lockbox window: a `.age` file opens for
unlocking, anything else is added to the list of things to lock. Double-clicking a `.age` file
opens it in Lockbox too.

## Your key

Your key has two halves:

| Part | What it is | Can I share it? |
|---|---|---|
| **Public key** (starts with `age1pq1`) | Lets people lock files *for you* | Yes, freely |
| **Secret key** | Opens files locked for you | **Never** — keep it on paper only |

Lockbox keeps your secret key on this computer, protected by your **passphrase**. Without
the passphrase, the stored key is useless to anyone who finds it.

On the **Keys** page you can:

- **Show as QR code**, **Copy** (on a phone: **Share**) your public key to give it to
  someone. See [Sharing keys with QR codes](#sharing-keys-with-qr-codes).
- **Move my key to another device** — shows your key as a QR code for your own new phone or
  computer.
- **Make a backup** — shows a page with your secret key and recovery instructions. Print
  it. Anyone holding that paper can open your files, so store it like a passport.
- **Save protected copy** — saves the passphrase-protected key file, e.g. to a USB stick.
  It still needs your passphrase.
- **Change passphrase**.
- **Replace my key** — import a key from a backup, e.g. on a new computer. Files locked only
  for the old key can't be opened with the new one, so make a backup first.

Before showing your secret key, moving it, saving a protected copy or changing the
passphrase, Lockbox first asks the device to confirm it's you: your fingerprint, face or
screen lock on a phone, Windows Hello on Windows, Touch ID or your password on a Mac, and
your account password on Linux (when installed from the `.deb` or `.rpm`). Then it asks for
your passphrase as usual. If the device has none of these set up, only the passphrase is
asked, and Lockbox tells you once that setting one up adds protection.

Lockbox uses **post-quantum** keys: they are designed to stay safe even against future
quantum computers, which matters for files kept for many years.

### New computer

Install Lockbox, open **Keys**, and under **I already have a key** paste the secret key from
your backup page, or press **Choose a key file…** and pick a protected copy you saved (for
example `lockbox-key.age` on a USB stick). On a phone you can also scan the QR code on the
backup page, or move the key from your other device with a QR code (see
[Moving your key to your new device](#moving-your-key-to-your-new-device)). Choose a
passphrase for the new device. Everything you locked before opens again.

## Sharing keys with QR codes

Keys are long, so Lockbox can show them as QR codes for another device to read.

### Giving someone your public key

On **Keys**, press **Show as QR code**. On their phone, the other person opens Lockbox, goes
to **Keys → Saved keys → Add a key** and presses **Scan a QR code**. Lockbox fills in the
key; they give it a name and press **Save key**. The public key is safe to share, so you can also send it with
**Share** (phone) or **Copy** (computer).

Each saved key has a QR button too, so you can pass on someone else's key, like the family
recovery key, the same way.

### Moving your key to your new device

1. On the device that has your key, open **Keys → Move my key to another device**. Confirm
   it's you, type your passphrase, and Lockbox shows a QR code with a **transfer code**
   under it, like `K7QM-2XRA-9PTF`.
2. On the new device, open **Keys → I already have a key** and press **Scan a QR code** (or
   **Read a QR code from a picture**).
3. Choose a passphrase for the new device and press **Import key**. When asked, type the
   transfer code. Capital letters, spaces and dashes don't matter.

The QR code closes by itself after 2 minutes, and phones don't allow screenshots of it. Only
scan it with your own device: with the QR code and the transfer code, anyone could open your
files. A new code is made every time.

### Reading a QR code from a picture

If you have a photo or screenshot of a QR code, press **Read a QR code from a picture** and
choose it. This works on computers too, which have no camera scanning. Lockbox recognises
what the code holds: someone's public key goes to **Saved keys**, a key for you goes to
**I already have a key**, and anything else is reported as not a Lockbox key.

The camera is used only while you scan, only on your device, and nothing is saved or sent.

## Locking files

1. **What to lock** — press **Add files** or **Add folders** as many times as you like, or
   drop them on the window. Remove anything with ✕. If you add a folder, anything already
   added from inside it is included automatically.
2. **Who can open it** — tick the people whose keys may open the file. *Me* is your own key.
   Or choose **Anyone who knows a passphrase** (see [Passphrases](#passphrases)).
3. **Compression** — *Standard* is right almost always (see [Compression](#compression)).
4. **Save as** — Lockbox suggests a name next to your files, such as `Photos.tar.gz.age`.
   Press **Change…** to pick another name or folder.
5. Press **Lock**. You can **Cancel** at any time; nothing is left behind.

The locked file only appears when everything has worked. Lockbox never overwrites an existing
file: if the name is taken it suggests `Photos (2).tar.gz.age`.

## Unlocking a file

1. **Which file** — choose a `.age` file (or drop it on the window). Lockbox tells you
   whether it needs **your key** or a **passphrase**.
2. **Open it** — type your key's passphrase, or the file's passphrase.
3. **Where to put the files** — by default, next to the locked file. Lockbox always creates a
   **new folder** named after the file (for example `Photos`), so nothing is overwritten.
4. Press **Unlock**, then **Open folder**.

**See what's inside** lists the contents without unpacking anything. It also checks the whole
file, so it is a good way to confirm a backup is intact.

If a file is damaged, or was changed after it was locked, Lockbox says so and **unlocks
nothing** — you never get a half-restored folder.

## The family recovery key

People forget passphrases and computers break. The family recovery key is a safety net:

- One trusted family member creates a key and keeps its backup page safe.
- They share the **public** half with everyone else, who add it under **Keys → Saved keys**
  with *Use for every new file* ticked.
- Every file you lock can then also be opened by the recovery key. If you lose your key, that
  family member can still open your files.

You can untick the recovery key for a particular file on the Lock screen if you need to.

## Passphrases

- Use at least 10 characters. A short sentence is easier to remember and harder to guess
  than a short word with symbols: `our dog Pepa loves the beach`.
- Passphrases are case-sensitive. Check Caps Lock if one is refused.
- **Nobody can recover a forgotten passphrase** — not Lockbox, not the family. For your key,
  the printed backup page and the recovery key are what save you.
- When you lock a file **with a passphrase** instead of keys, anyone who knows that
  passphrase can open it, and the recovery key cannot. Use this for sending a file to
  someone who doesn't use Lockbox.

## Compression

Compression makes locked files smaller. It does not affect security.

| Choice | Ending | When to use it |
|---|---|---|
| **Standard** | `.tar.gz.age` | Almost always. Opens with any tools, on any computer. |
| **Smaller** | `.tar.xz.age` | Documents and text you want as small as possible. Slower. |
| **Faster** | `.tar.zst.age` | Large amounts of data when speed matters. |
| **No compression** | `.tar.age` | Photos, videos and music: they are already compressed. |
| bzip2 (under *More*) | `.tar.bz2.age` | Only if someone asks for it. |

The default is set on the [Settings](#settings) page; you can still pick another for each file.

## Settings

The **Settings** page has:

- **Language** — English or Spanish. *Same as the system* uses your computer's language when
  Lockbox has it, and English otherwise.
- **Theme** — light or dark. *Same as the system* follows your computer, and switches when it
  does.
- **Default compression** — what new locked files use unless you choose otherwise.

Changes are saved straight away. The page also shows the Lockbox version and where your key
and settings are kept.

## Opening files without Lockbox

Lockbox files use open standards, [age](https://age-encryption.org) and tar, so they can be
opened on any computer with those tools, even if Lockbox no longer exists. You need **age
version 1.3 or newer** for post-quantum keys.

1. Type the secret key from your backup page into a file called `key.txt`.
2. Run the command for the file's ending:

| File ends with | Command |
|---|---|
| `.tar.gz.age` | `age -d -i key.txt NAME.tar.gz.age \| tar -xzf -` |
| `.tar.xz.age` | `age -d -i key.txt NAME.tar.xz.age \| tar -xJf -` |
| `.tar.zst.age` | `age -d -i key.txt NAME.tar.zst.age \| tar --zstd -xf -` |
| `.tar.bz2.age` | `age -d -i key.txt NAME.tar.bz2.age \| tar -xjf -` |
| `.tar.age` | `age -d -i key.txt NAME.tar.age \| tar -xf -` |

For a passphrase-locked file, leave out `-i key.txt`; `age` asks for the passphrase. A
*protected copy* of your key also works directly: `age -d -i lockbox-key.age …` asks for its
passphrase first.

Lockbox also has a command-line tool, `lockbox`, for advanced users: run `lockbox --help`.

## Questions and problems

**"That passphrase isn't right."** Check Caps Lock and the keyboard language. For a key-locked
file, it is *your key's* passphrase that is needed.

**"Your key can't open this file."** The file was locked for other people. Ask whoever made
it to lock it for your public key too.

**"This file is damaged or was changed."** The file was corrupted (for example by a failing
USB stick) or tampered with. Lockbox refuses to unlock it. Use another copy.

**"This isn't a Lockbox file."** The file isn't encrypted with age.

**Some items "needed attention" after unlocking.** Lockbox skipped or renamed items that
would be unsafe or impossible to create, such as links pointing outside the folder, or names
that Windows doesn't allow. Everything else was unlocked.

**Where is my key stored?** In Lockbox's settings folder:
`%APPDATA%\io.github.DanSM-5.lockbox` on Windows, `~/.config/io.github.DanSM-5.lockbox` on
Linux. The file `identity.age` is your passphrase-protected key.

**Does locking delete my originals?** No. Delete them yourself once you have checked the
locked file (for example with **See what's inside**). Keep in mind that deleted files may be
recoverable from the disk.
