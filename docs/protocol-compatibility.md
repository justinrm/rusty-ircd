# Protocol compatibility

Implementation status is `unimplemented`, `partial`, or `implemented`. Verification status is `unverified` or `verified`. `verified` requires a named automated test or a recorded client session. A row can be implemented and still unverified. `verified` applies only to the behavior in that row. Representing or encoding a numeric does not verify that it was transmitted, and it does not verify that the input which produces it was handled.

An ENG-002 row marked `verified` names a test in `rusty-ircd-protocol`. That is not a TCP session and it is not wire-level verification.

Specifications cited below were the references for the approved architecture. Citing one here is not a claim that this tree follows it.

## Message syntax

| Item | Planned behavior | Specification | Milestone | Implementation | Verification |
|---|---|---|---|---|---|
| Client prefix parse | Parse a syntactically valid client-supplied source (`name`, `name@host`, `name!user`, or `name!user@host`) and retain its text. Parsing does not treat that source as the origin of the command. Nickname character policy is not applied. | <https://modern.ircdocs.horse/#source> | ENG-002 | implemented | verified, in-crate: `client_source_is_preserved_and_is_not_the_command` |
| Client prefix discard | During authoritative command processing, discard any client-supplied prefix. Every outbound prefix is built from state the server owns (A-PREFIX). | <https://modern.ircdocs.horse/#source> | ENG-004 | unimplemented | unverified |

## Commands

| Item | Planned behavior | Specification | Milestone | Implementation | Verification |
|---|---|---|---|---|---|
| CAP | `LS`, `LIST`, `REQ`, `ACK`, `NAK`, and `END`. Offered set is empty until a capability milestone adds one. C-003 must reconcile `cap-notify` before ENG-004 is accepted. | <https://ircv3.net/specs/extensions/capability-negotiation.html> | ENG-004 | unimplemented | unverified |
| PASS | Optional when no password is configured. When one is configured, the last `PASS` before both `NICK` and `USER` is checked. Mismatch is `464` and close. A later `PASS` is `462`. | <https://modern.ircdocs.horse/#pass-message> | ENG-004 | unimplemented | unverified |
| NICK | Validate, reserve the case-mapped key, `433` on collision. C-004 must distinguish an identical request from a case-only change. | <https://modern.ircdocs.horse/#nick-message> | ENG-004 | unimplemented | unverified |
| USER | Username truncated to `USERLEN`, stored with a leading `~`. Realname validation is C-008 and belongs in ENG-004. | <https://modern.ircdocs.horse/#user-message> | ENG-004 | unimplemented | unverified |
| PING | Reply with `PONG` carrying the same token, before and after registration. | <https://modern.ircdocs.horse/#ping-message> | ENG-004 | unimplemented | unverified |
| PONG | A matching `PONG` satisfies server keepalive. | <https://modern.ircdocs.horse/#pong-message> | ENG-004 | unimplemented | unverified |
| QUIT | Free the connection and nickname and tell channel peers once. | <https://modern.ircdocs.horse/#quit-message> | ENG-004 | unimplemented | unverified |
| LUSERS | Registration sends `251` and `255`, and also `252`, `253`, `254`, `265`, and `266`. Pending connections are counted by `253`, not as registered users. U-LUSER-ZERO is open. | <https://modern.ircdocs.horse/#lusers-message> | ENG-004 | unimplemented | unverified |
| MOTD | Registration ends with `422` until a MOTD exists. | <https://modern.ircdocs.horse/#motd-message> | ENG-004 | unimplemented | unverified |
| JOIN | `#` channels only. Comma-separated list up to four. `JOIN 0` parts every channel. First joiner is op. | <https://modern.ircdocs.horse/#join-message> | ENG-005 | unimplemented | unverified |
| PART | Comma-separated list up to four. The last member destroys the channel. | <https://modern.ircdocs.horse/#part-message> | ENG-005 | unimplemented | unverified |
| PRIVMSG | One target. A comma is `407` and no delivery. Non-members of a channel get `404` (A-EXTMSG). The sender is not echoed (A-NOECHO), subject to C-007 when the sender is the explicit recipient. | <https://modern.ircdocs.horse/#privmsg-message> | ENG-005 | unimplemented | unverified |
| NOTICE | One target. No automatic error reply (A-NOTICE). C-007 must reconcile that rule with `407`. | <https://modern.ircdocs.horse/#notice-message> | ENG-005 | unimplemented | unverified |
| NAMES | One channel. Split `353` on nick boundaries, then `366`. `@` marks a channel operator. | <https://modern.ircdocs.horse/#names-message> | ENG-005 | unimplemented | unverified |
| TOPIC | Members may query. Only a channel operator may set or clear (A-TOPIC). Length and outbound fit are C-008. | <https://modern.ircdocs.horse/#topic-message> | ENG-005 | unimplemented | unverified |
| TOPIC query after clear | After an operator clears the topic, a member's query with no topic parameter receives `331` and does not receive `332`. Clearing stays operator-only (A-TOPIC). | <https://modern.ircdocs.horse/#topic-message> | ENG-005 | unimplemented | unverified |
| WHOIS | One nickname. Pending reservations are not visible. | <https://modern.ircdocs.horse/#whois-message> | ENG-005 | unimplemented | unverified |

`MODE` is not planned. U-MODE-WRITE remains unresolved. `message-tags` is not planned until U-TAG-ESCAPE is reviewed.

## Protocol foundation

These rows are the ENG-002 crate. They do not include TCP, registration, or command execution.

| Item | Behavior | Specification | Milestone | Implementation | Verification |
|---|---|---|---|---|---|
| CRLF framing | A CRLF-terminated payload is one message. The delimiter is not part of the payload. Input may arrive in any fragments, and one chunk may contain several messages. | <https://modern.ircdocs.horse/#message-format> | ENG-002 | implemented | verified, in-crate: `complete_crlf_message_strips_delimiter`, `every_split_of_crlf_yields_one_message`, `several_messages_in_one_chunk` |
| Lone LF | A lone LF ends a message. It is not sent. | <https://modern.ircdocs.horse/#compatibility-with-incorrect-software> | ENG-002 | implemented | verified, in-crate: `complete_lone_lf_message_strips_delimiter`, `every_split_of_lone_lf_yields_one_message` |
| Empty lines | A delimiter with an empty payload is ignored. | <https://modern.ircdocs.horse/#message-format> | ENG-002 | implemented | verified, in-crate: `empty_lines_are_ignored` |
| Lone CR | A CR that is not followed by LF is payload, not a delimiter. The parser then rejects the CR. Modern IRC permits treating lone CR as a delimiter; this crate does not. U-IRCTEST-PREFIX remains open. | <https://modern.ircdocs.horse/#compatibility-with-incorrect-software> | ENG-002 | implemented | verified, in-crate: `lone_cr_is_payload_not_a_delimiter`, `embedded_controls_and_invalid_utf8` |
| Inbound budget | The budget is 512 bytes counted as the payload plus a CRLF. A lone LF consumes that same two-byte budget. 510 payload bytes are accepted with either terminator. 511 payload bytes are oversized for both. See A-LEN. | <https://modern.ircdocs.horse/#message-format> | ENG-002 | implemented | verified, in-crate: `payload_of_510_with_crlf_is_accepted`, `payload_of_510_with_lone_lf_is_accepted`, `payload_of_511_with_crlf_is_oversized`, `payload_of_511_with_lone_lf_is_oversized_and_not_truncated` |
| Oversized recovery | An oversized line is reported once, not truncated, and not parsed. Bytes through the next LF are discarded. Later lines are framed. The framer holds at most 510 payload bytes and one pending CR. It does not close a connection. | <https://modern.ircdocs.horse/#errinputtoolong-417> | ENG-002 | implemented | verified, in-crate: `oversized_line_resynchronizes_on_lf_and_frames_the_next_message`, `byte_at_a_time_oversized_input_emits_once_and_never_buffers_past_511`, `repeated_oversized_lines_stay_bounded_and_then_frame` |
| UTF-8 | A framed payload that is not UTF-8 is rejected. It is not decoded as Latin-1. `UTF8ONLY` is not advertised here. | <https://modern.ircdocs.horse/#client-to-server-protocol-structure> and A-UTF8 | ENG-002 | implemented | verified, in-crate: `embedded_controls_and_invalid_utf8` |
| Command grammar | A command is one or more ASCII letters, normalized to uppercase, or exactly three digits. | <https://modern.ircdocs.horse/#command> | ENG-002 | implemented | verified, in-crate: `middle_parameters_and_command_normalization`, `numeric_command_keeps_three_digits`, `malformed_syntax` |
| Parameters | Middle and trailing parameters parse into one list. An empty trailing parameter is kept. More than 15 parameters parse. Encoding refuses more than 15 and refuses a non-final parameter that is empty, contains a space, or starts with `:`. | <https://modern.ircdocs.horse/#parameters> | ENG-002 | implemented | verified, in-crate: `empty_trailing_parameter`, `sixteen_parameters_parse`, `parameter_count_and_illegal_middle_placement` |
| Unknown command | A syntactically valid command with no special meaning in this crate parses. `421` is not produced. | <https://modern.ircdocs.horse/#command> | ENG-002 | implemented | verified, in-crate: `unknown_command_is_syntactically_valid` |
| Unsupported tags | A payload whose first byte is `@` is rejected. Tags are not parsed or stripped. The read cap stays 512 bytes. The error text does not include the line. | <https://ircv3.net/specs/extensions/message-tags.html> | ENG-002 | implemented | verified, in-crate: `unsupported_tags_are_rejected_without_exposing_the_line` |
| Fallible encoding | `encode` writes one CRLF-terminated line of at most 512 bytes, or returns an error. It does not truncate. Callers fit trailing text on a UTF-8 character boundary before encoding. | A-OUTBOUND and <https://modern.ircdocs.horse/#message-format> | ENG-002 | implemented | verified, in-crate: `exact_512_byte_line_encodes_and_513_does_not`, `caller_fits_utf8_on_a_char_boundary_before_encode`, `valid_message_is_crlf_terminated` |
| Embedded NUL, CR, and LF | Parse and encode reject NUL, CR, and LF in the message. Error text does not include the payload. | <https://modern.ircdocs.horse/#parameters> and A-SECRETS | ENG-002 | implemented | verified, in-crate: `embedded_controls_and_invalid_utf8`, `embedded_controls_are_rejected`, `control_errors_do_not_include_the_payload` |
| ASCII casemapping | `A-Z` and `a-z` are equivalent. Other bytes are not folded, including `[]\~` versus `{}|^` and non-ASCII letters. The display string is unchanged. `CASEMAPPING` is not advertised here. | <https://modern.ircdocs.horse/#casemapping-parameter> and A-CASE | ENG-002 | implemented | verified, in-crate: `ascii_letters_match_and_rfc1459_extras_do_not`, `non_ascii_is_not_casefolded`, `canonical_key_folds_ascii_only_and_leaves_the_display_form` |

## Capability behavior

| Item | Planned behavior | Specification | Milestone | Implementation | Verification |
|---|---|---|---|---|---|
| CAP version | Store the highest version the client sends. Answer a later lower `LS` in that request's shape. Versions above 302 use 302 behavior. | <https://ircv3.net/specs/extensions/capability-negotiation.html> | ENG-004 | unimplemented | unverified |
| Empty LS | `CAP * LS :` while unregistered. No capability values. No `CAP NEW` or `CAP DEL` until C-003 is resolved. | <https://ircv3.net/specs/extensions/capability-negotiation.html> | ENG-004 | unimplemented | unverified |
| cap-notify | Not implemented. C-003 requires ENG-004 to enable it implicitly for CAP 302 and to honor a valid enable request. Omitting it from `LS` does not reject that request. | <https://ircv3.net/specs/extensions/capability-negotiation.html> | ENG-004 | unimplemented | unverified |
| echo-message | Not offered. Senders do not receive their own `PRIVMSG` or `NOTICE` unless a future milestone implements this capability. | <https://ircv3.net/specs/extensions/echo-message> | not scheduled | unimplemented | unverified |
| message-tags | Not offered. Client read cap stays 512 bytes until this exists. | <https://ircv3.net/specs/extensions/message-tags> | not scheduled | unimplemented | unverified |
| sasl | Not offered. | <https://ircv3.net/specs/extensions/sasl-3.1> | not scheduled | unimplemented | unverified |

## Numerics

| Item | Planned behavior | Specification | Milestone | Implementation | Verification |
|---|---|---|---|---|---|
| 001 RPL_WELCOME | First numeric of the welcome burst. The nick is the one the server assigned. | <https://modern.ircdocs.horse/#rplwelcome-001> | ENG-004 | unimplemented | unverified |
| 002 RPL_YOURHOST | Second numeric of the welcome burst. | <https://modern.ircdocs.horse/#rplyourhost-002> | ENG-004 | unimplemented | unverified |
| 003 RPL_CREATED | Third numeric of the welcome burst. | <https://modern.ircdocs.horse/#rplcreated-003> | ENG-004 | unimplemented | unverified |
| 004 RPL_MYINFO | Fourth numeric. C-006 must produce a valid line with no mode letters and no empty middle parameter. | <https://modern.ircdocs.horse/#rplmyinfo-004> | ENG-004 | unimplemented | unverified |
| 005 RPL_ISUPPORT | One or more lines. Tokens are only those this server implements. See the token table. | <https://modern.ircdocs.horse/#rplisupport-005> | ENG-004 | unimplemented | unverified |
| 251 RPL_LUSERCLIENT | Required LUSERS reply. Counts registered users. | <https://modern.ircdocs.horse/#rplluserclient-251> | ENG-004 | unimplemented | unverified |
| 252 RPL_LUSEROP | Sent. Zero operators is U-LUSER-ZERO. | <https://modern.ircdocs.horse/#rplluserop-252> | ENG-004 | unimplemented | unverified |
| 253 RPL_LUSERUNKNOWN | Counts unregistered connections, including pending nick reservations. | <https://modern.ircdocs.horse/#rplluserunknown-253> | ENG-004 | unimplemented | unverified |
| 254 RPL_LUSERCHANNELS | Counts existing channels. Zero is U-LUSER-ZERO. | <https://modern.ircdocs.horse/#rplluserchannels-254> | ENG-004 | unimplemented | unverified |
| 255 RPL_LUSERME | Required LUSERS reply. | <https://modern.ircdocs.horse/#rplluserme-255> | ENG-004 | unimplemented | unverified |
| 265 RPL_LOCALUSERS | Local client count. | <https://modern.ircdocs.horse/#rpllocalusers-265> | ENG-004 | unimplemented | unverified |
| 266 RPL_GLOBALUSERS | On a standalone server this matches the local count. | <https://modern.ircdocs.horse/#rplglobalusers-266> | ENG-004 | unimplemented | unverified |
| 331 RPL_NOTOPIC | Reply to a member's topic query when the channel has no topic. | <https://modern.ircdocs.horse/#rplnotopic-331> | ENG-005 | unimplemented | unverified |
| 332 RPL_TOPIC | Topic query for a member when the channel has a topic. | <https://modern.ircdocs.horse/#rpltopic-332> | ENG-005 | unimplemented | unverified |
| 353 RPL_NAMREPLY | Split on nick boundaries so each line encodes within 512 bytes. | <https://modern.ircdocs.horse/#rplnamreply-353> | ENG-005 | unimplemented | unverified |
| 366 RPL_ENDOFNAMES | One trailing numeric after the `353` lines. | <https://modern.ircdocs.horse/#rplendofnames-366> | ENG-005 | unimplemented | unverified |
| 401 ERR_NOSUCHNICK | Unknown or pending nickname. | <https://modern.ircdocs.horse/#errnosuchnick-401> | ENG-005 | unimplemented | unverified |
| 403 ERR_NOSUCHCHANNEL | Unknown channel on `PART` and topic operations that require one. | <https://modern.ircdocs.horse/#errnosuchchannel-403> | ENG-005 | unimplemented | unverified |
| 404 ERR_CANNOTSENDTOCHAN | Channel `PRIVMSG` that cannot be delivered, including a non-member (A-EXTMSG) and a relay that cannot fit. | <https://modern.ircdocs.horse/#errcannotsendtochan-404> | ENG-005 | unimplemented | unverified |
| 407 ERR_TOOMANYTARGETS | A comma in `PRIVMSG` or `NOTICE`. C-007 decides what `NOTICE` does instead of an error reply. Modern IRC lists this numeric under `PRIVMSG` and does not give it a heading anchor. | <https://modern.ircdocs.horse/#privmsg-message> | ENG-005 | unimplemented | unverified |
| 417 oversized-frame detection | Detect a payload over 510 bytes for both CRLF and lone LF, and do not truncate it. Detection is not a transmitted reply. C-005 is resolved in A-LEN. | <https://modern.ircdocs.horse/#errinputtoolong-417> | ENG-002 | implemented | verified, in-crate: `payload_of_511_with_crlf_is_oversized`, `payload_of_511_with_lone_lf_is_oversized_and_not_truncated` |
| 417 ERR_INPUTTOOLONG encoding | Represent numeric `417` and encode `:<server> 417 <client> :Input line was too long`. A successful encoding does not verify transmission and does not verify oversized-input handling. | <https://modern.ircdocs.horse/#errinputtoolong-417> | ENG-002 | implemented | verified, in-crate: `numeric_417_representation_and_encoding` |
| 417 ERR_INPUTTOOLONG transmission | Send `417` on the TCP connection when an oversized frame is detected. Close the connection if the stream can no longer be framed (A-LEN). Oversized-input handling is verified on the connection, not by the encoder. | <https://modern.ircdocs.horse/#errinputtoolong-417> | ENG-003 | unimplemented | unverified |
| 417 registered-client regression | After registration, an oversized inbound line still gets `417`, is not truncated, and closes the connection when the stream can no longer be framed (A-LEN). | <https://modern.ircdocs.horse/#errinputtoolong-417> | ENG-004 | unimplemented | unverified |
| 421 ERR_UNKNOWNCOMMAND | Well-formed unknown command after registration. | <https://modern.ircdocs.horse/#errunknowncommand-421> | ENG-004 | unimplemented | unverified |
| 422 ERR_NOMOTD | Sent when registration completes and no MOTD is configured. | <https://modern.ircdocs.horse/#errnomotd-422> | ENG-004 | unimplemented | unverified |
| 431 ERR_NONICKNAMEGIVEN | `NICK` without a nickname. | <https://modern.ircdocs.horse/#errnonicknamegiven-431> | ENG-004 | unimplemented | unverified |
| 432 ERR_ERRONEUSNICKNAME | Nickname that fails the character or length rules. | <https://modern.ircdocs.horse/#errerroneusnickname-432> | ENG-004 | unimplemented | unverified |
| 433 ERR_NICKNAMEINUSE | Case-mapped key already reserved or registered. | <https://modern.ircdocs.horse/#errnicknameinuse-433> | ENG-004 | unimplemented | unverified |
| 442 ERR_NOTONCHANNEL | Topic query or change from a non-member. | <https://modern.ircdocs.horse/#errnotonchannel-442> | ENG-005 | unimplemented | unverified |
| 451 ERR_NOTREGISTERED | Command other than the pre-registration set. | <https://modern.ircdocs.horse/#errnotregistered-451> | ENG-004 | unimplemented | unverified |
| 461 ERR_NEEDMOREPARAMS | Missing required parameter. | <https://modern.ircdocs.horse/#errneedmoreparams-461> | ENG-004 | unimplemented | unverified |
| 462 ERR_ALREADYREGISTERED | `USER` or `PASS` after the point A-REG defines. | <https://modern.ircdocs.horse/#erralreadyregistered-462> | ENG-004 | unimplemented | unverified |
| 464 ERR_PASSWDMISMATCH | Wrong configured password, then close. | <https://modern.ircdocs.horse/#errpasswdmismatch-464> | ENG-004 | unimplemented | unverified |
| 482 ERR_CHANOPRIVSNEEDED | Topic change by a non-operator. | <https://modern.ircdocs.horse/#errchanoprivsneeded-482> | ENG-005 | unimplemented | unverified |

## ISUPPORT tokens

| Item | Planned value | Milestone | Implementation | Verification |
|---|---|---|---|---|
| CASEMAPPING | `ascii` | ENG-004 | unimplemented | unverified |
| NICKLEN | `30` | ENG-004 | unimplemented | unverified |
| USERLEN | `12`, including the leading `~` | ENG-004 | unimplemented | unverified |
| HOSTLEN | `45` | ENG-004 | unimplemented | unverified |
| UTF8ONLY | present | ENG-004 | unimplemented | unverified |
| CHANTYPES | `#` | ENG-005 | unimplemented | unverified |
| CHANLIMIT | `#:16` | ENG-005 | unimplemented | unverified |
| CHANNELLEN | `50` | ENG-005 | unimplemented | unverified |
| TOPICLEN | `390`, subject to C-008 | ENG-005 | unimplemented | unverified |
| TARGMAX | `JOIN:4,PART:4,PRIVMSG:1,NOTICE:1,NAMES:1,WHOIS:1` | ENG-005 | unimplemented | unverified |

`004` does not advertise mode letters. Channel operator status is visible in `NAMES` as `@`. `CHANMODES` is not advertised.
