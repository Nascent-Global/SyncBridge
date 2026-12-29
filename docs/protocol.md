# Protocol

This page describes everything SyncBridge sends over the network, with the constants as the code has them. All of it is in `rust/crates/core/src/net/`. Each section names the file it comes from.

There are three kinds of traffic:

1. **Questions over UDP multicast**, to find devices on the local network. They are plain text and not encrypted.
2. **Pairing connections** over QUIC, where two devices that have never met learn each other's fingerprint.
3. **The link**, one lasting QUIC connection between two paired devices. Everything a person does goes over it.

## Ports and names

| What | Value | Where |
|---|---|---|
| The link, on the computer | UDP 48371 | `Side::port` in `net/mod.rs` |
| The link, on the phone | UDP 48372 | `Side::port` in `net/mod.rs` |
| Questions to computers | UDP 48368 | `Side::question_port` in `net/nearby.rs` |
| Questions to phones | UDP 48369 | `Side::question_port` in `net/nearby.rs` |
| Multicast group for questions | `239.255.83.66` | `GROUP` in `net/nearby.rs` |
| Pairing by number, on the computer | UDP 28373 | `PAIRING_BY_NUMBER` in `net/mod.rs` |
| Pairing by code, on the computer | UDP 28374 | `PAIRING_BY_CODE` in `net/mod.rs` |
| Pairing, on the phone | Any free UDP port. The answer says which | `net/session.rs` |
| Pairing by code, in the CLI | UDP 48370 | `rust/crates/cli/src/job.rs` |

The phone and the computer use different ports everywhere, so that both can run on one computer for testing.

A computer's ports are fixed, so that a firewall can be told to let them in: UDP 48368, 48371, 28373 and 28374 (`computer_ports` in `net/mod.rs`). A pairing port can still be held for a moment by the pairing session before it, so a new session waits up to 2 seconds for it. If another program keeps the port, the session takes any free one, reports `PortTaken`, and the code or the answer says which port it is. Behind a firewall that one can't be reached.

The two pairing ports are below 32768, because from there on up Linux hands out ports to any program that needs one for a moment. The ports for questions and for the link are in that range and stay, because older versions ask for them by number.

QUIC connections name the protocol they speak (ALPN). The two sides must name the same one, or the connection fails. All three are in `net/node.rs`.

| Name | For |
|---|---|
| `syncbridge/2` | The link |
| `syncbridge-pair-code/1` | Pairing with a code |
| `syncbridge-pair-number/1` | Pairing by comparing a number |

Pairing has its own names so that a pairing port, which lets strangers knock, can never be used for anything else.

A pairing node also takes in much less than one for the link, so a stranger cannot fill the memory: one two-way stream, no one-way streams, no datagrams, at most 16 KB that nobody has read yet (`PAIRING_WINDOW`), and at most 128 connections at once (`PAIRING_CONNECTIONS`). More are refused.

## Identity and fingerprints

Source: `net/identity.rs`, `net/trust.rs`, `net/node.rs`.

Every device makes a self-signed certificate and a private key the first time it starts (`Identity::create`). The **fingerprint** is the BLAKE3 hash of the certificate, 32 bytes. It is written as 64 hexadecimal characters, and as 43 characters of base64url inside a pairing code.

The identity is saved in one file: the length of the certificate (4 bytes, big-endian), the certificate, then the key. On Unix the file is created readable only by its owner (mode `0600`). A damaged identity file is an error. It is never silently replaced, because every paired device would stop trusting this one. It is first written to a file named `identity.new` beside it, with the same mode, and then renamed, so a crash cannot leave half an identity.

QUIC includes TLS. SyncBridge configures it like this:

- TLS 1.3 only.
- Both sides show a certificate. There is no certificate authority. A device is trusted if its fingerprint is already known (`Trust::check`).
- The handshake signatures are checked as usual, which proves the other device holds the private key for the certificate it showed.
- Remembered sessions and session tickets are switched off on both sides, because they would skip the trust check.
- The server name is always `syncbridge`. It is required by TLS but not checked.
- A quiet connection sends a keep-alive every 5 seconds. A connection that hears nothing for 15 seconds is dropped.
- Connecting waits at most 5 seconds for an answer (`PATIENCE` in `net/node.rs`).

A node for the link trusts exactly one fingerprint: the paired device's. A node for pairing either trusts anyone (the side that waits) or exactly one fingerprint (the side that calls). See below.

A failed TLS check arrives as `Error::NotTrusted`. A mismatch of protocol names arrives as "the devices expected different things" (`net/error.rs`).

## Finding devices on the network

Source: `net/nearby.rs`, `net/networks.rs`.

Questions are UDP datagrams sent to the multicast group, with a time-to-live of 1 so they stay on the local network. They go out on every network the device is on that can carry multicast, which a phone's own hotspot needs. Answers are sent straight back to the address the question came from. Every message starts with `SYNCBRIDGE 1`.

Anyone on the network can answer, so an answer proves nothing. Trust comes only from pairing and from the fingerprint that every connection checks.

### Question 1: who is here?

Used before pairing. The question names the kind of device that is wanted and says nothing about who asks.

```text
SYNCBRIDGE 1 SEARCH COMPUTER
```

or `SEARCH PHONE`. A device that can be paired with right now answers:

```text
SYNCBRIDGE 1 COMPUTER
<fingerprint, 64 hex characters>
<port where it waits for pairing>
<name>
<model>
```

| Constant | Value |
|---|---|
| How often the question is asked (`ASK_EVERY`) | Every 2 seconds |
| How long an answer is remembered (`FORGET_AFTER`) | 7 seconds |
| Most devices kept (`MAX_FOUND`) | 32 |
| Longest name or model (`MAX_TEXT`) | 60 characters. Control characters are removed |

`Search` does the asking. `Beacon::for_everyone` does the answering, and only runs while a device is waiting to be paired (`Session::be_found`). `Search::is_blocked` is true when the question could not be sent at all: no network, or no permission.

### Question 2: where are you?

Used by the link, when the paired device does not answer at its last known address. The question names nobody.

```text
SYNCBRIDGE 1 WHERE
<32 random bytes, base64url>
<mark>
```

The mark is a BLAKE3 hash in key-derivation mode (context `syncbridge 2026 where are you`) of the asker's fingerprint, the wanted device's fingerprint, the random bytes and a zero port. Only a device that knows both fingerprints can tell that the question is for it. The answer:

```text
SYNCBRIDGE 1 HERE
<port where it waits for the link>
<mark>
```

Here the mark uses the context `syncbridge 2026 here I am` and covers the answering device's fingerprint, the asker's fingerprint, the same random bytes and the port. The asker accepts an answer only if the mark fits one of the values it sent.

| Constant | Value |
|---|---|
| How often it is asked (`ASK_PAIRED_EVERY`) | Every second, during a round of calling |
| Questions a beacon remembers having answered (`REMEMBER`) | 64. A repeated question is not answered again |
| How often a beacon looks for new networks to listen on (`CHECK_NETWORKS_EVERY`) | Every 3 seconds. In between it sleeps until a question arrives |

This has a limit: fingerprints are not secret. Someone who already learned both fingerprints could recognise the question. It gives nothing away to anyone else, and nobody can use it to get in, because the connection that follows still checks the certificate.

`Beacon::for_paired` answers this question. The link starts one for as long as it runs.

### Listing networks

Rust's standard library cannot list network interfaces, so `net/networks.rs` calls the system's `getifaddrs` and `setsockopt` directly. It works the same way on macOS, Linux and Android. On Windows the same file has a short half of its own: it sets the network to send on through Windows' own `setsockopt`, and takes the one address the system would use by itself in place of a list, so a Windows computer on a cable and on Wi-Fi at once only looks on one of them. It is the only unsafe code used for finding devices.

## Pairing

Pairing is how two devices learn each other's fingerprint. There are two ways. `Session` in `net/session.rs` runs either one in the background and reports `Event`s: `Waiting`, `Code`, `Number`, `Paired`, `Failed`, and `PortTaken` when another program has the port it asked for.

After pairing, each device has saved the other's fingerprint, last address, name and model in its list of paired devices (`Paired` in `net/paired.rs`). **Only the fingerprint is trusted.** The address is a hint for where to call first. The name is whatever the other device calls itself and is never used to recognise it. Names and models are cleaned on arrival: control characters are removed, they are cut to 60 characters, and an empty name becomes "Unnamed device".

Both apps keep exactly one paired device. Pairing with a new one replaces the old one (`Paired::replace`).

### With a code

Source: `net/pairing.rs`, `Session::show_code`, `Session::use_code`.

The computer shows a code as a QR code. The code is a link:

```text
syncbridge://<address>:<port>/<fingerprint>/<secret>
```

The fingerprint is 32 bytes and the secret is 16 random bytes, both as base64url without padding (`net/text.rs`). The Android app registers the `syncbridge` scheme, so the phone's own camera app can open the link too.

Anyone can make a code, and the link calls its address from then on. So a code only works if the address is a local one (`is_local`): `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `169.254.0.0/16`, `fc00::/7`, `fe80::/10`, or the device itself. An IPv4 address written as an IPv6 one is judged as the IPv4 address it is. Anything else is `Error::BadCode`. A computer on a network that hands out public addresses still shows a code, but the phone refuses it.

1. The computer opens a pairing node on its port for codes. It accepts connections from anyone. It makes a code with a new secret.
2. The phone reads the code. It opens a node that trusts only the fingerprint in the code, and connects to the address in the code. If something else answers there with another certificate, TLS fails and the secret is never sent.
3. The phone opens a stream and sends the secret (16 bytes), then its name and its model.
4. The computer compares the secret with its own, by comparing BLAKE3 hashes of the two so that timing gives no hints. If it is wrong, it answers NO and the phone reports `Error::BadCode`. If it is right, the computer marks the secret as spent, then answers YES and sends its name and model. A second phone with the same code gets a NO, even while the first one is still busy.
5. The phone saves the computer, then answers YES.
6. The computer saves the phone.

| Constant | Value |
|---|---|
| How long a code works (`CODE_LASTS` in `net/session.rs`) | 5 minutes. After that the session fails with `Error::CodeExpired`. The desktop app then shows a new code |
| How long each visitor gets (`PATIENCE` in `net/pairing.rs`) | 10 seconds |
| How often a code works | Once. The secret is never used again, also when pairing goes wrong after the YES. Then the session fails, and the desktop app shows a new code |

Everyone who connects to the pairing node is checked at the same time, so a stranger who connects and says nothing does not hold up the real phone. Only 128 of them together would.

### By comparing a number

Source: `net/number.rs`, `Session::ask`, `Session::be_found`.

One device picks the other from a list of devices found on the network. Both screens then show a six-digit number, and the people compare them.

1. The device that waits (`be_found`) opens a pairing node that accepts anyone, and starts a beacon so that it can be found.
2. The device that asks (`ask`) opens a node that trusts only the fingerprint from the answer it got, and connects. Anyone could have sent that fingerprint, but at least it has to be the same device.
3. The asker opens a stream and sends the BLAKE3 hash of a 32-byte random value, then its name and model. Sending the hash first locks the value in.
4. The answerer sends its own 32-byte random value, then its name and model.
5. The asker sends its random value. The answerer checks it against the hash. If it does not fit, pairing stops and no number is shown.
6. Both work out the number: a BLAKE3 hash in key-derivation mode (context `syncbridge 2026 pairing number`) of the asker's fingerprint, the answerer's fingerprint, the asker's value and the answerer's value, reduced to six digits and shown like `482 913`.
7. Both show the number. Each sends YES or NO when its person has answered. One NO is enough to stop, with `Error::Declined`.
8. If both said YES, both save the other device, each as soon as it knows.

A device that has said YES and then leaves takes its YES with it. The other one keeps listening after that YES, hears the connection end, and stops with `Error::Cancelled`, so the number goes from its screen and the next device can ask. If the goodbye gets lost, that takes up to 15 seconds.

A session can be ended at any moment, also just after that. If this device has already saved the other one, the session still delivers its YES first, so that both have the same idea. `Session::finish` ends a session and returns its last events, which can include `Paired`.

The number is made from both certificates. Someone in the middle would have to use a different certificate towards each side, and that produces two different numbers. Because the random values are locked in first, nobody can pick a value that makes the numbers match, and each try has a chance of one in a million.

There can be more than one try, though. The asker knows the number as soon as step 4 has arrived, before the answerer's screen shows anything. Someone in the middle could let one device show its number, and meanwhile visit the other one again and again until a visit has the same number. So the answerer gives its random value to at most 5 visitors in 3 minutes (`Visits`), which is longer than a number stays on a screen. Every visit that got the value counts, whatever became of it. At five, the next visitor waits until the oldest visit is 3 minutes old. That leaves someone in the middle a chance of about five in a million while a number is showing.

The cost is that a stranger can use up the five visits, and so block pairing by number for 3 minutes at a time. Pairing with a code still works then, and `Session::is_paused` tells the interface when to suggest that.

| Constant | Value |
|---|---|
| Time for everything that does not wait for a person (`PATIENCE`) | 10 seconds |
| Time for the asker to send its random value, step 5 (`TIME_TO_REVEAL`) | 5 seconds |
| Time for people to compare (`TIME_TO_COMPARE`) | 2 minutes |
| Visitors listened to at the same time, with those in line (`MAX_VISITORS`) | 16. More have to wait |
| Visitors who get the answerer's random value (`MAX_VISITS`, `VISITS_PER`) | 5 in 3 minutes |

The device that waits listens to everyone who connects at the same time (`greet`), so one who connects and says nothing does not hold up the real device. Sixteen of them together still can, for 10 seconds at a time. Steps 4 to 8 happen with one visitor at a time. That keeps one number on the screen, and it is needed for safety: whoever has the answerer's random value can work out the number before anyone sees it. A visitor waits in line for at most 10 seconds, which is when the asker gives up too.

The interface hears `Failed` only about a visitor whose number was shown. An answer from the person counts only for the last number the interface has read, never for the next one. `Session::answer_to` also takes the number that was on the screen, for when another one arrived just before the person tapped.

The protocol lets either kind of device ask, and lets each wait for its person before it says YES. The apps use less of it. The phone is always the one that asks, and the computer the one that waits, while its Connect screen or its panel is open. The tap on the computer's name is the phone's yes: its engine sends YES as soon as it has the number (`pairing_events` in `mobile/src/events.rs`), and the phone shows the number while it waits. So the comparing is done by one person, at the computer, who says "Yes, they match" or "No".

What that gives up: the computer is still safe from a phone that isn't the right one, because its person compares. The phone is not safe from a computer that isn't the right one. Whatever the phone was tapped on can answer YES by itself, and nobody at the phone has compared anything. Pairing with a code doesn't have this gap, because the code carries the computer's fingerprint. See [privacy-and-security.md](privacy-and-security.md).

The phone's engine still answers computers that look for phones while the app is looking and nothing is paired (`Engine::look`), so that a computer can tell the local network works. A computer that asks to pair that way gets a NO at once, and the phone shows nothing.

## The link

Source: `net/link.rs`.

A `Link` keeps one device connected to the one it is paired with, for as long as it exists. It reports `LinkEvent`s and takes commands.

### Who calls whom

**Both devices call**, because either one can be the first to come back. Each listens on its link port and each tries to connect to the other.

One round of calling (`Dialer::try_once`):

- It connects to the last known address of the other device.
- At the same time it asks "where are you?" on the network. Every address that answers is tried too, up to 8 addresses in a round (`MAX_TRIES`).
- A round takes at most 5 seconds (`ROUND`).

If the round fails, the link waits and tries again. The pause is 1 second after the first round and doubles each time, up to 60 seconds (`FIRST_PAUSE`, `LONGEST_PAUSE`). After a connection is lost, it waits half a second before the first call (`BREATH`), because calling at once is pointless if the other device left on purpose.

When a link starts, the port can still be held by a link that was just dropped. It retries opening the port for up to 2 seconds (`PORT_PATIENCE`).

### PICKED: agreeing on one connection

A QUIC connection being open proves little: when one side calls, the other can still refuse it a moment later. So the first stream on every link connection is PICKED.

1. The computer opens a stream and sends the PICKED byte. It means "let's use this connection from now on".
2. The phone answers YES.

This has 5 seconds to finish. Only then does the link count the connection.

Because both devices call, there can be two connections for a moment. The computer decides which one is used, so the two can never disagree: **a call from the phone wins over the computer's own call**, whichever came first. The phone decides nothing. It uses whichever connection the computer picked last. The spare connection is closed by the computer once no file, remote, open question, offered address or ring is using it. It is checked 2 seconds after it became spare, and again every 2 seconds while something is still on it (`SPARE_LASTS`).

### Here and away

The link reports `Here { address }` when a connection is agreed, and also when the other device turns up at another address. A connection can survive such a move without anything saying so, so the link looks at the address again on every wake, when a DETAILS arrives, and when it checks a spare connection. It reports `Away` when the last connection is gone. A link starts out away, without an event.

The link does not save the new address itself. The interface does that with `Paired::moved` on `Here`, so that a late event cannot bring back a device that was just disconnected.

A device that vanishes without a goodbye is noticed after 15 seconds, when the idle timeout runs out. A device that quits says goodbye by closing the connection, which is noticed at once.

### Disconnecting

Closing a QUIC connection carries a number that says why. There are two, in `net/node.rs`:

| Number | Constant | Meaning |
|---|---|---|
| 0 | `GOODBYE` | Every ordinary reason: quitting, a link that starts again, a connection that isn't needed or doesn't answer. Older versions only send this |
| 1 | `FORGOTTEN` | Someone disconnected the two devices. Only `Link::disconnect` sends it, on every connection to the other device |

The device that hears `FORGOTTEN` reports `Away` and then `Forgotten`, and stops calling and listening. Its interface decides what to do about that. It counts only on a connection that both agreed on with PICKED. Those are encrypted and belong to the paired device, so nobody else can send it. Silence, an error, or any other number is an ordinary goodbye.

While a file is being sent, quinn holds the closing message back until there is room on the connection, and once a connection is closing there never is. So a link that ends stops its files and texts first, and sends a PING. The answer means that the way is clear. It waits at most 250 milliseconds for that (`MAKE_ROOM`), which is part of the half second that ending a link may take.

Nobody confirms it. If the other device is away, or the message is lost, the other device is not told, and nothing is kept to tell it later. An older version looks at no number, so it sees an ordinary goodbye.

### Wake and PING

An interface calls `Link::wake` when the network changed, the device woke up, or someone tapped "Try again".

- With no connection, the link starts a round of calling right away instead of waiting out its pause.
- With a connection, the link sends a PING on it. If no YES comes back within 4 seconds (`PING_PATIENCE`), it closes the connection, and calling starts again.

### While the other device is away

Nothing is queued. `send` fails right away with `Error::Away`. `send_clip` and `send_picture` fail right away with `ClipFailed`. `offer_address` is answered with `Away`, `ring` is refused with `Away`, and `close_alert` returns false. Details and alerts are dropped without a word.

## Streams on the link

Source: `net/protocol.rs`, `net/send.rs`, `net/receive.rs`, `net/clip.rs`, `net/picture.rs`, `net/details.rs`, `net/alert.rs`, `net/remote.rs`, `net/question.rs`, `net/address.rs`, `net/ring.rs`.

Everything on the link gets its own bidirectional QUIC stream, so nothing can hold up anything else. Either side can open one. The first byte says what the stream is about.

| Byte | Kind | Who opens it | Asked first? |
|---|---|---|---|
| 1 | FILE | Whoever sends a file | Yes |
| 2 | PICKED | The computer, as the first stream of a connection | No |
| 3 | PING | Either | No |
| 4 | FOLDER | Whoever sends a folder | Yes, once for all of it |
| 5 | CLIP | Whoever copied text | No |
| 6 | DETAILS | Either, about itself | No |
| 7 | ALERT | The phone | No |
| 8 | ALERT GONE | The phone | No |
| 9 | REMOTE | The phone. Refused unless the person at the computer allowed it | With 10 |
| 10 | REMOTE ASK | The phone | This is the question |
| 11 | ALERTS ASK | The computer | This is a question too |
| 12 | ADDRESS | Whoever offers a web address | This is a question too, about the address it carries |
| 13 | PICTURE | Whoever copied a picture | No |
| 14 | ALERT CLOSE | The computer | No |
| 15 | RING | The computer | No. The phone can say no when it rang too often |

Any other first byte is refused (`Error::BadMessage`).

Bytes 12 to 15 are newer than the rest. A version from before them refuses each, and it is never sent one: every device says in its details what it can do (see DETAILS), and a call for something the other device didn't say it can do fails at once, with nothing sent. The same holds the other way round. What a device's own interface didn't say it can do (`Link::set_can`, all off for every new link) never reaches that interface, even if the other device sends it anyway.

Shared pieces:

| Piece | Encoding |
|---|---|
| Answer | 1 byte: `1` is YES, `0` is NO. Anything else is refused |
| Short text (names, paths) | Length as 2 bytes, then UTF-8. From 1 to 1024 bytes (`MAX_TEXT`) |
| Long text (clips, details, alerts) | Length as 4 bytes, then UTF-8. The length is checked against the limit before any memory is set aside |
| Size | 8 bytes |
| Checksum | BLAKE3 of the file's bytes, 32 bytes |

All numbers are big-endian. Text that is not valid UTF-8 is refused.

Stopping halfway: either side can stop a stream without ending the connection. The sending half is wrapped in `Outgoing`, which resets the stream if it is dropped before it was finished. A plain end would look as if there was nothing more to say. The other side sees the reset as `Error::Cancelled`.

### FILE

1. Sender: the size (8 bytes), then the name as short text.
2. Receiver: YES or NO. NO arrives at the sender as `Error::Declined`.
3. Sender: the file's bytes, then the checksum.
4. Receiver: YES if it was saved, NO if not. NO arrives at the sender as `Error::Damaged`.

Details:

- The sender reads the file in pieces of up to 64 KiB (`CHUNK`). If the file got shorter or longer while it was being sent, the sender stops with `Error::FileChanged`, before the checksum, so the receiver keeps nothing.
- While the receiver has not answered, the sender can take the offer back by resetting the stream.
- The receiver keeps only the last part of the name it was sent, so a sender cannot choose a folder. Control characters are removed. A name made only of dots is refused and becomes "Unnamed file". A name that looks exactly like one of the hidden names below loses its dot, because it would be cleared away a day later. A name longer than 200 bytes is shortened in the middle so the extension survives (`safe_name`, `safe_part`).
- The receiver writes to a hidden file named `.syncbridge-<process id>-<count>.part` in the target folder. After the checksum fits and the file is flushed to the disk, it is renamed. A write that fails, on a full disk for example, counts as not saved. If the name is taken, it becomes `name (2).ext`, `name (3).ext` and so on. Nothing that is already there is replaced. A partial file deletes itself when the transfer fails or is cancelled.
- If the app was killed, a partial file or folder stays behind. Saving something into the same folder clears those away (`remove_leftovers`), but only what is directly in that folder, has exactly such a name with another process id, is a real file or folder and not a symbolic link, and has not changed for 24 hours. For a folder, everything in it counts. Anything uncertain stays.
- The receiver can also write into a file that is already open (`Save::To`). Android hands out open files instead of folders. Then what to do with half a file is up to whoever opened it.
- Progress is reported at most every 30 milliseconds (`PROGRESS_EVERY`), and once more at the end.

### FOLDER

A folder is one question and one answer for everything in it.

1. Sender: the size of all its files together (8 bytes), how many files (4 bytes), then the folder's name as short text.
2. Receiver: YES or NO.
3. Sender, for each file: its path inside the folder as short text with `/` between the parts, its size (8 bytes), the file's bytes, then its checksum.
4. Receiver: YES if all of it was saved, NO if not.

The receiver keeps all of it or none of it.

On the sending side (`FolderToSend` in `net/send.rs`):

- The folder is looked through before anything is sent. Symbolic links, empty folders and files named `.DS_Store` are left out. An empty folder cannot be sent.
- Files are listed in name order.
- At most 100,000 files (`MAX_FILES` in `net/protocol.rs`). A path inside the folder can be at most 1024 bytes.
- Only one file is open at a time.

On the receiving side (`Offer::accept_folder` in `net/receive.rs`):

- An offer of more than `MAX_FILES` files is refused before anyone is asked.
- Files go into a hidden folder named `.syncbridge-<process id>-<count>.folder`. It gets its real name once every file is there and checked. If the name is taken it becomes `name (2)`. A partial folder deletes itself when the transfer fails or is cancelled.
- Every part of a path is cleaned like a file name. A path with a part made only of dots (such as `..`) is refused. A path can have at most 40 parts (`MAX_DEPTH`).
- A file is created only if nothing is there yet, so two files with the same path cannot replace each other.
- The sizes must add up: more than was offered, or less at the end, is refused.
- A folder can only be saved into a folder (`Save::In`). Offering to save it into one open file declines it.

### CLIP

1. Sender: the text as long text. From 1 byte to 1 MiB (`MAX_CLIP`, 1,048,576 bytes).
2. Receiver: YES.

There is no question first. In the protocol a clip is only delivered. What the receiving app does with it is the app's business: see [features.md](features.md). The link gives sending a clip 5 seconds, then reports `ClipFailed`.

A clip that is a picture has a byte of its own, so text stays exactly as it was for an older version.

### PICTURE

A copied picture: the bytes of a PNG or JPEG file, as they are. Nothing in the engine opens the file or looks inside it.

1. Sender: the length (4 bytes), then the file. From 8 bytes to 5 MiB (`MAX_PICTURE`, 5,242,880 bytes).
2. Receiver: YES when it has it. NO when it doesn't take pictures, or there were too many.

- `Picture::new` refuses what is over 5 MiB (`PictureProblem::TooBig`) and what doesn't start like a PNG or a JPEG (`NotAPicture`), before anything is sent. So an app can say "too big for the clipboard, send it as a file" without a connection.
- The receiver decides before it reads anything (`picture::Arriving`). It says NO when its interface didn't say that it takes pictures, when 2 are already on their way in (`MAX_ARRIVING`), or when 8 came in the last 10 seconds (`MAX_PICTURES`, `PICTURES_PER`). Each picture takes up to 5 MiB of memory until the interface has read it.
- Then it checks the length before it sets memory aside, and reads the first 8 bytes and compares them with how the two kinds start (`89 50 4E 47 0D 0A 1A 0A` for PNG, `FF D8 FF` for JPEG) before it sets aside the rest. Anything else is `Error::BadMessage`.
- Sending and receiving each get 30 seconds (`PICTURE_PATIENCE`). The result comes as `ClipSent` or `ClipFailed`, like for text. To a device that didn't say it takes pictures it is `ClipFailed` with `Error::Declined`, and nothing is sent.
- The picture isn't kept or logged. `Debug` for a `Picture` only says its kind and its length.

### DETAILS

1. Sender: a few lines of text as long text. At most 4096 bytes (`MAX_DETAILS`).
2. Receiver: YES.

Each line is a key, a space and a value. A line that is not understood is skipped, so a newer device can say more to an older one.

| Line | Meaning |
|---|---|
| `os macOS 27.3` | The system |
| `model MacBook Air` | The model |
| `chip Apple M3` | The chip |
| `version 0.1.0` | The version of SyncBridge |
| `memory <used> <all>` | Memory in bytes |
| `disk <free> <all>` | Disk space in bytes |
| `battery <0 to 100> charging` or `battery <0 to 100> not` | The battery |
| `uptime <seconds>` | Time since the device started |
| `alerts yes` or `alerts no` | From the phone: whether its notifications are shown on the computer |
| `remote yes` or `remote no` | From the computer: whether the phone may control it right now |
| `text yes` or `text no` | From the computer: whether it can type what the phone sends in the remote. Missing from an older computer, which can't |
| `volume <0 to 100> muted` or `volume <0 to 100> not` | From the computer: how loud it plays, and whether its sound is off. Missing from an older computer and from one that can't tell, and then the phone has no slider |
| `links yes` | It asks its person about a web address that's offered, and opens it after a yes |
| `pictures yes` | It takes pictures on its clipboard |
| `media yes` | From the computer: it presses the media keys of the remote |
| `spot yes` | From the computer: it draws the spot around its pointer |
| `closing yes` | From the phone: it closes a notification that was closed on the computer |
| `ring yes` | From the phone: it rings when the computer asks |

Names are put on one line and cut to 60 characters (`MAX_NAME`). A `memory` or `disk` line is skipped if the second number is zero or smaller than the first. Details with nothing in them are not sent.

The last six lines are what a device can do with the newer things (`Can` in `net/details.rs`). Only what it can do gets a line, and only a clear `yes` counts: without one it can't, which is what every older version says by saying nothing. A device isn't believed when it claims what only the other kind can do: `media`, `spot` and `volume` from a phone, `closing` and `ring` from a computer.

The interface sends details when the other device arrives and every minute after that. The link fills in `alerts`, `remote`, `text`, `volume` and the six lines above itself, from `Link::set_alerts_on`, `Link::allow_remote`, `Link::set_takes_text`, `Link::set_volume` and `Link::set_can`, and when one of them changes it sends the last details again right away. The volume is the exception: a knob that's turned changes it all the time, so a change of volume goes out at most every 250 milliseconds (`VOLUME_EVERY`), and what waits is replaced by what's newer, so the last one always goes. One set of details is on its way at a time, and then only the newest goes, so what arrives last is true.
 Nobody waits for the answer: if a DETAILS stream does not arrive, the next one will do.

### ALERT

1. Phone: the notification as long text. At most 4096 bytes (`MAX_ALERT`). A longer one is cut off.
2. Computer: YES.

The text is four parts, separated by line breaks:

```text
<key>
<app name>
<title>
<text, which can have lines of its own>
```

The key is the same for a notification and for what replaces it later, like a chat that gets another message. It means nothing else to the computer. The key, the app name and the title are each put on one line and cut to 200 characters (`MAX_LINE`). An alert without an app name, or with neither a title nor a text, is refused on both ends.

Notifications go one at a time: the next ALERT or ALERT GONE waits for the YES to the one before, or for 5 seconds. Streams can overtake each other, and a notification that arrived after the news that it's gone would stay.

The line has a limit for a computer that is slow: 50 ALERTs (`MAX_ALERTS`) and 1,000 ALERT GONEs (`MAX_GONE`), and the oldest of that kind is dropped. The computer has the same line for ALERT CLOSE, with the same limit of 1,000. A notification never pushes out the news that one is gone. When one is gone or replaced before it was sent, the old one leaves the line. When the computer goes away, the line is emptied.

### ALERT GONE

1. Phone: the key of a notification that isn't there any more, as short text.
2. Computer: YES.

The key is tidied and cut to 200 characters like in ALERT, so the two match. An empty one is refused on both ends. It can be about a notification that the computer never got. An older computer doesn't know this byte, refuses the stream, and keeps the notification. The connection goes on.

### ALERT CLOSE

The other way round from ALERT GONE: the computer's person closed a notification there, so the phone closes it too.

1. Computer: the key that the phone gave the notification, as short text.
2. Phone: YES. It only means that it arrived.

- The key is tidied and cut to 200 characters like in ALERT, so it matches. An empty one is refused on both ends. The length is checked before the key is read.
- `Link::close_alert` returns false, and sends nothing, while the phone is away or didn't say `closing yes`. They go one at a time, like the phone's own news.
- The phone's link passes on at most 200 in 10 seconds (`MAX_CLOSES`, `CLOSES_PER`), and none unless its interface said that it closes them. The rest is dropped.
- The link doesn't know which keys are the phone's. The phone's engine does (`mobile/src/keys.rs`): it only tells the app about a key that it sent since the computer arrived, and only once. It remembers at most 256 keys of at most 1,024 bytes each, forgets the oldest first, forgets one when it's gone from the phone, and forgets all of them when the computer goes away. It hands the app the key as Android gave it, not the tidied one.
- `Debug` for the key (`AlertKey`) only says how long it is.

### ADDRESS

One device offers a web address, the other one's person is asked, and whoever offered hears the answer. Nothing in the engine opens anything: the interface gets the checked address and opens it after a yes.

1. Asker: the length of the address (2 bytes), then the address. From 1 to 2,048 bytes (`MAX_ADDRESS`).
2. Other: YES or NO, when the person there has answered. After a NO, how many seconds it lasts (2 bytes).

The answer has the shape and the times of REMOTE ASK and ALERTS ASK below (`ANSWER_PATIENCE`, `QUESTION_LASTS`, `NO_LASTS`, 6 questions in a minute). What differs:

- Only an address that passes `WebAddress::new` travels: http or https, a plain host name of at most 60 characters or four numbers, an optional port, and nothing but the ordinary letters and signs of an address. So no space, line break or control character, nothing that can't be seen or that turns text around, no letter that only looks like another, and no name in front of the host. It's checked before it leaves. When it arrives, the length is checked first, and then the address has to be exactly what the same check hands out. Anything else is refused before the hub or a person sees it. `web_address` is the same check for both apps.
- Every offer is a new question, so each has an id (`AddressEvent::Asked { id, address }`), and `Link::answer_address` names it. A yes never counts for an address that wasn't on the screen.
- One is open at a time in each direction, and the newest counts. On the asking side a new offer takes back the one before, which is answered with `NoAnswer`. On the other side the question before gets `AskOver` before the new one comes up.
- After a NO, every offer gets the same NO for 30 seconds, whichever address it is about, and nobody is asked.
- A device whose interface can't open addresses lets go of the stream without a word, like an older version, and the asker reports `TooOld`.
- The address isn't kept or logged. `Debug` for a `WebAddress` only says how long it is.

### RING

Ring my phone. A ring is one stream that stays open for as long as the phone rings.

1. Computer: nothing more than the byte.
2. Phone: YES, and it rings. Or NO and how many seconds it lasts (2 bytes), when it rang 4 times in the last 5 minutes (`MAX_RINGS`, `RINGS_PER`).
3. Nobody says anything while it rings. Ending the stream is the only message: the computer ends it to say stop, the phone ends it to say that it stopped there.

- The phone ends it by itself after 60 seconds (`RING_LASTS`). That clock is on the phone, in its link, because the phone is the one that makes the noise: it has to be able to stop when the computer sleeps, has frozen or has gone wrong, and a clock on the computer would need the network to reach it. The computer waits 10 seconds longer than that before it stops asking.
- A lost connection ends the ring too, and so does a link that ends on either side. So both always agree on whether it rings.
- There's one ring at a time. A second RING while it rings takes the place of the first: the phone goes on ringing, and it counts as one of the four. With 60 seconds each, at least one minute in five is quiet.
- The engine makes no sound. The phone's interface hears `RingEvent::Start` and `Stop`, and tells the link with `Link::ring_stopped` when someone picked the phone up. The computer hears `Ringing`, `Refused { why, wait }` (`Away`, `TooOld` or `TooOften`) and `Over { by_phone }`.
- A phone that didn't say `ring yes` lets go of the stream without a word, and a computer never rings.

### REMOTE

The phone as a trackpad, slide remote and keyboard for the computer. One stream stays open for as long as the phone shows its remote screen.

1. Phone: nothing more than the byte.
2. Computer: YES, or NO if nobody allowed the remote there (`Link::allow_remote`, off for every new link). When someone at the computer stops the remote (`Link::end_remote`), it's NO again until it is allowed anew. NO also when it was started more than 20 times in 10 seconds.
3. Phone: frames, until one side ends the stream.

A frame is always 5 bytes: what it is (1 byte), then two signed numbers (2 bytes each). Only after a text frame something follows: the text itself.

| First byte | Meaning | First number | Second number |
|---|---|---|---|
| 1 | The pointer moved | To the right | Down |
| 2 | The fingers scrolled | To the right | Down |
| 3 | A button | `0` left, `1` right | `1` down, `0` up |
| 4 | A key | `0` next, `1` back | `1` down, `0` up |
| 5 | Text follows | How many bytes of UTF-8, from 1 to 256 | Always `0` |
| 6 | A key that belongs to typing, pressed and let go | `0` Enter, `1` Backspace | How many times, from 1 to 256 |
| 7 | A media key | `0` play or pause, `1` next, `2` previous, `3` louder, `4` quieter, `5` mute | `1` down, `0` up |
| 8 | The spot around the pointer | `1` on, `0` off | Always `0` |
| 9 | How loud the computer plays | The level, from 0 to 100 | Always `0` |
| 10 | The computer's sound | `1` off, `0` on again | Always `0` |

Distances are in sixteenths of a point. There is no frame for Cmd, Ctrl or any shortcut, and nothing is held down while typing. That limits what can be said here, and not what can be reached with it: a pointer can do whatever a mouse can, and text can go into any field, also one that runs it as a command. Anything that isn't in the table ends the stream.

Media keys, the spot and the volume (`RemoteInput::Media`, `Spot`, `Volume`, `Mute`):

- An older computer ends the remote at a frame it doesn't know. So the phone only sends media keys to a computer that said `media yes`, the spot to one that said `spot yes`, and a level or a mute to one that said a `volume`. Everything else is left out on the phone, and what still arrives at a computer that didn't say so is thrown away. Letting go always gets through, so a key that went down while it was taken comes up again.
- A media key is held and let go by the rules of the two keys for slides: it counts as held for the silence of 3 seconds, the phone lets go of it when its app goes quiet, and it counts against the 100 presses a second. The spot and a mute count as presses too.
- The spot is only on and off. It comes in order with the movements, which still add up between two changes of it and never across one. Nothing says that it's off when the remote ends: `Remote::next` returning `None` means that too.
- A level comes from a slider that's dragged, so levels in a row are added up to the last one on both sides, like movements. They count against the 4,000 frames a second and not against the presses: a drag sends up to 200 a second. A level over 100, or anything in the second number, ends the remote.
- The engine only carries the numbers. Reading and setting the real volume is the computer's interface's job, which says how loud it is with `Link::set_volume`.

Typing (`RemoteInput::Text`, `RemoteInput::Typing`):

- The computer says in its details whether it can type (`text yes`, from `Link::set_takes_text`, off for every new link). The phone sends no text to a computer that didn't say so, which is every older one, and `Link::remote_text` answers false. Text that still arrives at a computer that can't type is thrown away.
- Text has no control characters in it and none of the characters a Mac takes for arrows and function keys, so a letter can't stand in for a key that has no frame (`RemoteText`). The phone leaves them out before sending. A new line from the keyboard becomes Enter.
- The length is checked before anything is read, and there is always room for the longest piece, so nothing is set aside for what a phone claims. A wrong length, text that isn't UTF-8 or has a control character in it ends the remote: after it nobody could tell where the next frame starts.
- The phone takes at most 4,096 bytes of typing in a second (`MAX_TYPED`), all of a piece or none of it. The computer ends the remote above 16,384 (`MAX_TEXT`). A pressed Backspace or Enter counts as one byte.
- What was typed isn't kept or logged on either side. `Debug` for a piece of text only says how long it is, and what still waited on the phone is dropped when the remote ends.

How the end is made certain:

- The interface on the computer gets a `Remote` and reads it on a thread of its own. `Remote::next` returns `None` when it is over, on every way out: the phone closed it, a connection or link was lost, the remote was switched off or ended at the computer, the phone sent nonsense, or the program that feeds it crashed. That is the moment to let go of what is held down.
- While something is held down, the phone sends an empty movement when it has sent nothing else for half a second (`STILL_HOLDING`). After 3 seconds of silence (`HOLD_PATIENCE`) the computer ends the remote. A lost connection alone would take 15 seconds to notice.
- The phone only does that while its app is alive. The app says every half second that the finger is still down (`Link::remote_still_down`), and any other input says so too. When it was silent for a second and a half (`APP_PATIENCE`), the phone lets go of everything, and the remote stays open.
- Once it is over, nothing more comes out, also not what had arrived before. So that a last tap still counts, the phone waits 50 milliseconds between its last frame and the end (`LAST_LOOK`).

How it stays quick:

- Nobody answers a frame. The stream goes before files whenever there is room for a packet, and inputs do not pass through the link's own queue. The first movement leaves at once, later ones at most every 5 milliseconds (`SEND_EVERY`).
- It cannot overtake packets that are already in the air, or waiting in the router. A big file on slow Wi-Fi can still be felt.

How it stays small: movements in a row are added up on both sides, and at most 256 inputs wait on either (`MAX_WAITING`). More than 4,000 frames or 100 presses in a second end the remote (`MAX_FRAMES`, `MAX_PRESSES`).

There is one remote at a time. A new one takes the place of the one before. An older computer does not know the byte and refuses the stream, which the phone reports as `TooOld`.

### REMOTE ASK and ALERTS ASK

Some things can only be allowed on the other device. One device asks, and the other brings up the question for its person. Source: `net/question.rs`.

| Byte | Asked by | Decided on | About |
|---|---|---|---|
| 10 | The phone | The computer | May the phone be its remote? |
| 11 | The computer | The phone | Will the phone show its notifications there? |

1. Asker: nothing more than the byte.
2. Other: YES or NO, when the person there has answered. After a NO, how many seconds it lasts (2 bytes).

The rules are the same for both:

- The asker waits 2 minutes (`ANSWER_PATIENCE`) and then resets the stream. The other device takes the question away when that happens, when the connection is lost, when either side disconnects the two, or after 2 and a half minutes (`QUESTION_LASTS`).
- There is one question at a time about each thing. Asking again while it is open is the same question, and the newest stream gets the answer.
- If it is allowed already, the answer is YES at once and nobody is asked. After a NO, the answer stays NO for 30 seconds (`NO_LASTS`). More than 6 questions in a minute are answered with NO as well. The seconds after the NO say when asking can work again, and an asker never takes more than 5 minutes for true (`LONGEST_NO`). If the seconds are missing or cut off, or the answer is neither YES nor NO, it counts as a NO of 30 seconds.
- A YES allows nothing by itself. The interface does that first (`Link::allow_remote(true)`, or Android's own page and `Link::set_alerts_on(true)`) and then answers (`Link::answer_remote`, `Link::answer_alerts`).

Each question has a byte of its own instead of one byte for all and a second one that says which. The first version with the remote sends 10 and nothing after it, so a second byte could not be told from one that is late.

With older versions: one that does not know the byte refuses the stream, which the asker reports as `TooOld`. The first version with the remote answers 10 with a NO and no seconds, which counts as 30. When it asks, it reads the NO and lets go of the seconds.

### PICKED and PING

Both are one byte from the opener and a YES back. PICKED is only valid as the first stream of a connection. A PICKED that arrives later is refused.

## What the events look like

`LinkEvent` in `net/link.rs` is what an interface reads.

| Event | Meaning |
|---|---|
| `Here { address }` | The other device is connected, at this address |
| `Away` | The connection is gone. The link keeps trying |
| `Forgotten` | Someone disconnected the two devices, over there. Follows `Away`. The link is over. Files that were under way may get no event of their own |
| `Offered { id, name, size, folder }` | The other device wants to send this. `folder` is the number of files when it is a folder. Answer with `accept` or `decline` |
| `Progress { id, bytes_done, size }` | How far a file is, in either direction |
| `Saved { id, path }` | It arrived. The path is missing when it went into a file that was already open |
| `Sent { id }` | The other device has it |
| `Failed { id, error }` | One file did not make it. The link keeps going |
| `Clip { text }` | The other device copied this text |
| `ClipPicture { picture }` | The other device copied this picture |
| `Address(event)` | About a web address that's offered. Where it's asked `Asked { id, address }` and `AskOver { id }`, where it was offered `Answered { id, answer, wait }` |
| `ClipSent { id }`, `ClipFailed { id, error }` | How sending a clip went, text or picture |
| `Alert { alert }` | A notification showed up on the phone |
| `AlertGone { key }` | The notification with this key isn't on the phone any more |
| `AlertClosed { key }` | On the phone: the notification with this key was closed on the computer |
| `Ring(event)` | About ringing the phone. On the phone `Start` and `Stop`, on the computer `Ringing`, `Refused { why, wait }` and `Over { by_phone }` |
| `Remote(event)` | About the remote. On the computer `Asked`, `AskOver`, `Started { remote }` and `Ended`, on the phone `Answered { answer, wait }`, `Opened`, `Refused { why }` and `Closed { by_computer }` |
| `AlertsAsk(event)` | About the question for the phone's notifications. On the phone `Asked` and `AskOver`, on the computer `Answered { answer, wait }` |
| `Details { details }` | The other device said this about itself |
| `Stopped(error)` | The link itself cannot work and has given up, for example because its port could not be opened. Start a new one to try again |

Several files can move at once, so events and answers carry an id. Ids come from one counter that all links in the app share (`new_id`), so they are never reused while it runs, also not by a new link.

## The saved list of paired devices

Source: `net/paired.rs`.

A small text file, one device per line, oldest first:

```text
<fingerprint, 64 hex characters> <address> <name><tab><model>
```

It is saved by writing a new file and renaming it over the old one, so a crash cannot leave half a list. A list that cannot be read is an error, not an empty list.
