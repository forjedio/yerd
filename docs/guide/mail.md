# Mail Capture

Yerd ships a built-in **mail-capture SMTP server** - a local sink that catches
every email your apps "send" and keeps it for you to inspect, Herd-style. Point
your app's mailer at it and password resets, order confirmations, and queued
notifications land in Yerd instead of a real inbox. Nothing is ever relayed:
**captured mail never leaves your machine**.

It's the local-dev counterpart to Mailpit / MailHog / Mailtrap, except there's
nothing to install or run - it's part of the [`yerdd` daemon](./daemon) that
already runs your sites, PHP, HTTPS, and DNS.

## In the desktop app

<ThemedImage light="/images/mail-light.webp" dark="/images/mail-dark.webp" alt="The Mail page: the inbox beside an HTML order confirmation on the Preview tab, with its PDF attachment and one blocked remote image" />

The [desktop app](./desktop-app) surfaces mail capture on its own **Mail** page
in the sidebar. It's the richest way to drive
capture and read what's been caught.

- The page is the **inbox**: the captured messages on the left (unread ones
  marked with a dot and counted beside **Inbox**) and the open message on the
  right. In a narrow window the list becomes a table and a message opens in a
  drawer.
- The toolbar shows the **capture status**: **Capturing on 2525** when the
  listener is up, **Port 2525 in use** when capture is on but the port was busy
  at startup, or **Capture off**. Right after you toggle capture it reads
  **Restart Yerd to apply** until the daemon restarts.
- **Setup** holds the **Capture outgoing mail** switch, the SMTP address with a
  **Change port** link to Settings ▸ Application Ports (both changes take
  effect on the next daemon restart), and the Laravel `.env` mail keys
  (`MAIL_HOST`, `MAIL_PORT`, …) ready to copy, with an editable From name and
  address.
- **All apps** filters the inbox to one sending app (the sender's display name,
  else the site that sent it, else the address), and the trash button clears
  every captured message.
- The pop-out button opens the separate **Mails** window with the same inbox and
  reader, so you can keep captured mail next to your editor and browser.

<ThemedImage light="/images/mail-setup-light.webp" dark="/images/mail-setup-dark.webp" alt="The Mail setup dialog: the capture switch, the SMTP address with Change port, and the Laravel .env keys filled in from the From name and address" />

In a narrow window the inbox becomes a table with the sending app, recipient
and time, and a message opens in a drawer over it:

<ThemedImage light="/images/mail-compact-light.webp" dark="/images/mail-compact-dark.webp" alt="The Mail page in a narrow window, listing captured mail as a table" />

Captured mail is tracked as **read or unread**. New messages count toward an
unread badge that shows in three places: a pill on the sidebar **Mail** item
(click it to open the Mails window), an orange dot on the tray icon, and a
**Mail (N)** label in the tray menu. Clicking a message marks it read, and unread
messages are highlighted in the list - the message auto-selected on open stays
unread until you click it - so the badge always reflects what you haven't looked
at yet.

## From the command line

```sh
# Mail capture is already on (loopback SMTP on 127.0.0.1:2525).
# Point your app's mailer at it, send a mail, then:

yerd mail list          # newest-first table of captured emails
yerd mail show 000003   # one email's headers + body
yerd mail clear         # delete everything captured so far
```

## On by default

Mail capture is **enabled by default**. The daemon binds a tiny SMTP listener on
`127.0.0.1:2525` (the `DEFAULT_MAIL_PORT`) at startup - no setup, no elevation, no
`.test` resolution required. It speaks just enough SMTP for a dev mailer (`EHLO`,
`MAIL FROM`, `RCPT TO`, `DATA`, `QUIT`); there is **no AUTH and no TLS**, and every
recipient is accepted.

::: info Local only, never relayed
The server is a *sink*, not a relay. A captured message is written to disk and
surfaced for inspection - it is never forwarded to a real mail server, so you can
exercise your app's email flows with zero risk of a stray message reaching a real
person.
:::

::: tip Bind failure is non-fatal
If port `2525` is already in use (another capture tool, say), the daemon logs a
warning and runs with capture *not listening* - your sites are never taken down by
a busy mail port. `yerd status` reports whether the listener actually bound.
:::

## Pointing an app at Yerd

Configure your app's mailer to talk plain SMTP to `127.0.0.1:2525` with no
authentication and no encryption. For a Laravel app, that's a four-line change to
`.env`:

```ini
MAIL_MAILER=smtp
MAIL_HOST=127.0.0.1
MAIL_PORT=2525
MAIL_ENCRYPTION=null
# No MAIL_USERNAME / MAIL_PASSWORD - the capture server has no auth.
```

Send a mail (a password reset, `php artisan tinker` + `Mail::raw(...)`, a queued
job) and it's captured immediately. Any framework or language works the same way -
anything that can send SMTP to a loopback port with no auth and no TLS.

::: warning Don't point production at it
This is a development convenience with no authentication and no transport
security. It binds loopback only and is not meant to be reachable from a network.
Keep these settings to your local `.env`.
:::

## Reading captured mail from the CLI

Three subcommands cover the common loop. See the
[Mail CLI reference](../reference/cli/mail) for the precise output shapes.

```sh
yerd mail list
# ID      FROM                        SUBJECT
# 000003  Example <hi@example.com>    Password Reset
# 000002  shop@acme.test              Your order shipped
# 000001  no-reply@acme.test          Welcome
```

`yerd mail list` prints a newest-first table of `ID`, `FROM`, and `SUBJECT`. Pass
an id to `yerd mail show` to read one message:

```sh
yerd mail show 000003
# From:    Example <hi@example.com>
# To:      you@app.test
# Subject: Password Reset
#
# Your OTP is 416063.
```

`show` prints the headers and the **text body**. A message that carries only an
HTML body (no plain-text part) shows a short note pointing you at the GUI viewer,
which can render it. `yerd mail clear` deletes every captured email.

::: tip Machine-readable output
Like every `yerd` command, the mail commands accept the global `--json` flag for
scripting: `yerd mail list --json` emits the captured-email metadata as JSON, and
`yerd mail show <id> --json` emits the full decoded message (headers and both
bodies).
:::

## The viewer

The reader on the [desktop app](./desktop-app)'s **Mail** page and in the
standalone **Mails** window (opened with the Mail page's pop-out button, the
sidebar unread badge, the tray's **Mail** item or ⇧⌘M) decodes each message for
you: a rendered **HTML** body on the **Preview** tab, the raw HTML source as
text on **HTML**, the plain-text body on **Text** and every header on **Headers**. From the GUI you can read, delete individual
messages, clear everything, open **file attachments**, and follow **http(s) /
mailto / tel** links in both HTML and plain-text bodies (they open in your OS
browser / handler).

<ThemedImage light="/images/mails-light.webp" dark="/images/mails-dark.webp" alt="The standalone Mails window with a password-reset email open" />

The HTML body is sanitized with **DOMPurify** and rendered in a **Shadow DOM**
in the reader (so link clicks work reliably on macOS WKWebView). Openable
`http(s)` / `mailto` / `tel` links are stamped and opened via the OS browser /
handler; in-page `#section` links scroll the message, and any other link does
nothing, so a message can never navigate the app. The message is contained in
its pane: its styles can't position anything over the rest of the window.
Inline images referenced by `cid:` are embedded as `data:` URLs.
Remote images, stylesheets, CSS backgrounds (including `image-set()`) and
table `background` attributes (e.g. a logo served over `https://`) are **blocked
by default** so merely opening a message cannot phone home. Local ones always
load: anything on your Yerd TLD (a logo at `https://shop.test/logo.png`),
`localhost` or a loopback address is served by your own machine. A bar beside the
tabs says what was blocked (for example "1 remote image blocked"); use **Load**
when you want it, and **Hide** to block it again. The **Headers** tab lists those
URLs under **Remote content**.

While **Preview** is open, an **Auto / Light / Dark** control beside the tabs
changes how the message itself is shown, never the app's theme, and is
remembered. **Auto** follows your system; **Light** and **Dark** apply the
message's own light or dark styles. A message without dark styles looks the
same in every mode.

<ThemedImage light="/images/mail-headers-light.webp" dark="/images/mail-headers-dark.webp" alt="The Headers tab of a captured email, listing every header and the blocked tracking image under Remote content" />

Non-inline attachments appear in a band under the
message header and open with the OS default app; **Delete** removes the open
message after a confirmation. A message whose body can't be read (for example a
missing `.eml` file) still offers **Delete** in the reader.

## Configuration

Mail-capture settings live in your [config file](../reference/configuration) under
a `[mail]` table:

```toml
[mail]
enabled = true
port = 2525
```

Both keys default (enabled, port `2525`), so a config written before mail capture
existed still works - and a default install emits no `[mail]` table at all. You
normally don't hand-edit this; drive it through the [desktop app](./desktop-app),
which keeps the config in sync.

::: warning Changes apply on the next daemon restart
Changing the port or toggling capture on/off is saved immediately but takes effect
on the **next daemon start/restart** - there's no hot rebind. Run
`yerd restart daemon` to apply a change right away.
:::

Captured mail is stored under the daemon's data directory at `<data>/mail`, one
`.eml` file per message plus an `index.json` metadata cache. The store keeps a
bounded number of recent messages (the oldest are evicted past the cap) and is
always available - already-captured mail stays listable and clearable even when
capture is turned off.

## See also

- [Mail CLI reference](../reference/cli/mail) - `list`, `show`, `clear` in detail
- [The Desktop App](./desktop-app) - where the Mail view and Mails viewer live
- [Configuration Reference](../reference/configuration) - the `[mail]` table
- [The Daemon](./daemon) - how `yerdd` binds the capture server
- Developer deep-dive: [yerd-mail](../developer/crates/yerd-mail)
