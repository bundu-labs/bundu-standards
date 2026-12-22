# The Bundu Order

**Version 5.1.0, proposed.** It becomes a standard when the owner adopts it. Licence: CC BY 4.0 for
the text, CC0 for [`order.json`](order.json), which holds every rule and value below as data.

The Bundu Order is how the ecosystem chooses its numbers. It has two rules:

- **The rule of number** is about how many: which counts the ecosystem builds with, what each one
  means, and when a set is left uncounted.
- **The rule of measure** is about how large: which sizes a screen may use.

It was first written as the Mukoko Order in March 2026, and became
[the Bundu Order](https://bundu.org/newsroom/the-bundu-order-v5-0-1) in July 2026. The rule of
number follows that text. The rule of measure was set for
[the Bundu floor](https://standards.bundu.org/bundu-floor/) in November 2026, and 5.1.0 makes it part
of the Order, for every size on a screen.

> "Thou hast ordered all things in measure, and number, and weight." Wisdom 11:21, the line that
> every version of the Order quotes.

## Who the Order serves

- **Someone reading on a small phone in full sun.** Sizes are rounded up from the accessibility
  recommendation, never down, so following the Order never makes text or a button smaller.
- **A developer or designer anywhere** can settle "is this size allowed?" with one line of code,
  and gets the same answer as everyone else building on the ecosystem.
- **A community that relies on our promises** can see which numbers are commitments, and which sets
  are still growing and so are not given a number.

## The rule of number

Seven numbers form the vocabulary. Each has a domain: the kind of decision where it is used.

| Number | Domain                | Used when the ecosystem                 | For example                                 |
| ------ | --------------------- | --------------------------------------- | ------------------------------------------- |
| 3      | Stability             | needs a structure that cannot tip over  | Three tiers, three modes in every app       |
| 4      | Foundation            | meets the physical world and its limits | Four sets of colours                        |
| 5      | Ethics                | makes a value judgement                 | Five Ubuntu questions                       |
| 7      | Covenant              | makes a binding commitment              | Seven covenants, seven colours in every set |
| 12     | Federation            | organises a collective (3 × 4)          | Twelve sections of the Manifesto            |
| 17     | Founding completeness | covers the full scope of digital life   | The seventeen mini-apps Mukoko began with   |
| 40     | Transformation        | personalises, and walks with someone    | Forty interest categories, as a commitment  |

3, 5, 7 and 17 are prime, and 4, 12 and 40 are built from primes. The Order's rule is that prime
numbers seal and composite numbers assemble.

**The Order governs how things are built, not how many things exist.** So its sets are of two kinds.

### Sealed sets

These are the Order itself. A count here changes only when the founder starts a revision.

| Count | Set                                                                                               |
| ----- | ------------------------------------------------------------------------------------------------- |
| 3     | The tiers: the Bundu Foundation governs, Nyuchi Africa operates, the products serve               |
| 3     | The sources of truth: two of the platform's, one personal                                         |
| 3     | The typefaces                                                                                     |
| 4     | The tokens, which are proposed: none has been issued                                              |
| 4 × 7 | The colours: minerals, heritage tones, system colours and experimental colours, seven in each set |
| 5     | The Ubuntu questions                                                                              |
| 5     | The Ubuntu pillars                                                                                |
| 5     | The Ubuntu principles                                                                             |
| 7     | The covenants                                                                                     |
| 1 + 6 | The mark: one cell ringed by six                                                                  |
| 12    | The sections of the Manifesto                                                                     |

### Sets that grow

- **Mini-apps can grow.** Seventeen is the founding set, the first that covered every part of daily
  digital life. It is a beginning and not a limit.
- **Products can grow,** Nyuchi's and everyone else's in the ecosystem.

What the Order asks of a new mini-app or product is how it is built. It answers the five questions,
keeps the seven covenants, takes its colour and its sizes from the shared tokens, describes its data
with Schema.org, and reads from the three sources of truth.

## The rule of measure

1. **Allowed sizes.** A length is allowed when it is a multiple of 3, a multiple of 7, or a prime.
2. **Round up.** Start from the recommended value (WCAG, Apple's Human Interface Guidelines or
   Material 3) and take the nearest allowed value at or above it, never below it.
3. **Layout steps on the seven.** Cards, containers and page layout use multiples of 7. The one
   exception is the page margin on phones, which is 17: the next allowed value at or above 16.
4. **It covers every length on a screen,** in CSS pixels or the platform's own unit (pt, dp).

| What               | The rule it takes                                                      |
| ------------------ | ---------------------------------------------------------------------- |
| Spacing            | Any allowed size; multiples of 7 for cards, containers and page layout |
| Controls and icons | Any allowed size                                                       |
| Type sizes         | Any allowed size                                                       |
| Corners            | The radius set below                                                   |
| Page margins       | The margin set below                                                   |
| Page widths        | A multiple of 7, as page layout                                        |
| Shadows            | Any allowed size, for each offset, blur and spread                     |
| Borders            | Any allowed size, and 1 for a hairline                                 |

**The hairline is the one size outside the rule.** 1 is not a prime or a multiple of 3 or 7, but
1px is the usual thin line for a border or divider, and rounding it up would double its weight. It
stays at 1px, for borders and dividers only.

### Common sizes and what they become

| Usual size | Any allowed size | On the seven |
| ---------- | ---------------- | ------------ |
| 4          | 5                | 7            |
| 8          | 9                | 14           |
| 10         | 11               | 14           |
| 12         | 12               | 14           |
| 16         | 17               | 21           |
| 20         | 21               | 21           |
| 24         | 24               | 28           |
| 32         | 33               | 35           |
| 40         | 41               | 42           |
| 48         | 48               | 49           |
| 64         | 66               | 70           |
| 80         | 81               | 84           |
| 128        | 129              | 133          |
| 1280       | 1281             | 1281         |

### Sizes the owner has set

| Set                   | Values                             | Decided                                              |
| --------------------- | ---------------------------------- | ---------------------------------------------------- |
| Unit                  | 7                                  | Mzizi's radius unit                                  |
| Corners               | 5, 7, 12, 14, 17, and a pill       | 2026-12-22, when the smallest moved from 4 to 5      |
| Page margins          | 17, 28, 35, 42, each a variable    | 2026-12-22: phone, tablet, desktop, and wide desktop |
| Controls on touch     | 42 standard, 45 for fields, 49, 56 | 2026-12-22                                           |
| Controls with a mouse | 28, 33, 36, 42                     | 2026-12-22                                           |

The control sizes are the height a person sees:

- **On touch,** 42 is the standard and 45 is for fields. 49 is only for hero buttons and calls to
  action. 56 is there for an extra large control, and nothing uses it by default.
- **With a mouse,** 28 is for dense screens, 33 is small, 36 is the standard and 42 is large. An
  extra large of 49 is drafted here, and the owner has not set it.

The area that responds to a tap is a separate size, and stays at least 45px on touch, as the Bundu
floor sets it. So a control drawn at 42 responds a little beyond its edge.

The minimum sizes for text, controls and spacing are
[the Bundu floor](https://standards.bundu.org/bundu-floor/). The floor says how small a size may be;
the Order says which sizes exist.

### What the rule does not measure

- **Anything that is not a length:** line height, contrast, opacity, aspect ratios, angles, time,
  percentages and shares of the window. Where a size is fluid, its smallest and largest values
  follow the rule and the values between them do not have to.
- **The width at which a layout changes.** A breakpoint describes the device, not something drawn.
- **Sizes that another standard or platform fixes,** such as a 16px favicon or a 1024px app store
  icon. They are used as published.

## Counts and sizes are separate

The seven numbers are for counts and what they mean. Styles and CSS follow the rule of measure
alone. So **4 and 40 are never sizes**: four sets of colours are right, and a 4px corner or a 40px
button is not. And 6 is an allowed size, though it is not one of the seven numbers.

The Order also places the background colours on primes: their lightness steps are 2, 3, 5, 7, 11, 13
and 17. Those are shades, not lengths, so the rule of measure does not apply to them.

## Check a size

```js
const allowed = (n) => {
  if (n % 3 === 0 || n % 7 === 0) return true;
  if (n < 2) return false;
  for (let i = 2; i * i <= n; i++) if (n % i === 0) return false;
  return true;
};
const roundUp = (n) => (allowed(n) ? n : roundUp(n + 1));
```

It takes whole numbers. `allowed(1)` is false: the hairline is the exception, and a checker names it.

This repository holds the published values to the rule on every change:
`workers/standards-api/src/pages.rs` reads `order.json` and checks its own sets, the table above and
every length in the Bundu floor.

## What the Order does not claim

- **It is a design decision, not a finding.** No study is cited here that 17px reads better than
  16px. The gains are that sizes never fall below the accessibility recommendation, and that
  everyone draws from the same set.
- **It allows many sizes:** 66 of the whole numbers from 1 to 100. It keeps sizes consistent only
  together with Mzizi's named tokens, which are a much shorter list.
- **It has a cost.** Most design tools and Tailwind count in 4 and 8, so people arriving from them
  have to convert.
- **Some screens draw at 1.5 device pixels to each CSS pixel.** There, an odd size lands on half a
  device pixel and is rounded when it is drawn, which even sizes avoid.

## Where each part comes from

| Part                                               | Source                                                                                                                                                  |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The seven numbers and their domains                | The Mukoko Order 4.0, March 2026; [the Bundu Order](https://bundu.org/newsroom/the-bundu-order-v5-0-1), July 2026                                       |
| Sealed sets, and sets that grow                    | [The Bundu Order](https://bundu.org/newsroom/the-bundu-order-v5-0-1), July 2026; owner, 2026-12-22: "Mini-apps can grow"                                |
| "Biblical mathematical patterns and prime numbers" | Owner, 2026-11-02, in Mzizi's brand guidelines                                                                                                          |
| Multiples of 3 or 7, or a prime; round up          | Owner, 2026-11-19, with the Bundu floor                                                                                                                 |
| Every kind of size                                 | Owner, 2026-12-22: "Cover everything"                                                                                                                   |
| 4 and 40 are counts, never sizes                   | Owner, 2026-12-22: "4 and 40 are for other things not styles and css"                                                                                   |
| The smallest corner, 5                             | Owner, 2026-12-22: "Make it 5"                                                                                                                          |
| Page margins from 17 to 42, as variables           | Owner, 2026-12-22; which step goes with which screen was matched in the draft                                                                           |
| Control sizes                                      | Owner, 2026-12-22: "42, 45, 49 and 56 these are the variables", "49 is only for hero buttons or CTA", and "42 for both" for the large size with a mouse |
| The hairline, and what the rule does not measure   | Drafted for this version, for the owner to confirm                                                                                                      |

A second text, kept in the Foundation's GitHub profile since October 2026, sealed the mini-apps at 17
and counted three pillars in place of the three tiers. The owner settled the counts on the July text
on 2026-12-22. Mzizi's code also cites a Mukoko Order 4.0.2, and no text of that version was found.

## Changes

- **5.1.0 (proposed, 2026-12-22).** First published on standards.bundu.org. Adds the rule of measure
  and its data file, and lists the sealed sets in one place.
- **5.0.0 to 5.0.2 (July to November 2026).** The Mukoko Order becomes the Bundu Order.
- **4.0 and 4.0.1 (March 2026).** The Mukoko Order.
