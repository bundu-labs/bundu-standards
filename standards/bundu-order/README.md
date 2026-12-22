# The Bundu Order

**Version 5.1.0, proposed.** It becomes a standard when the owner adopts it. Licence: CC BY 4.0 for
the text, CC0 for [`order.json`](order.json), which holds every rule and value below as data.

The Bundu Order is how the ecosystem chooses its numbers. It has two rules:

- **The rule of number** is about how many: which counts the ecosystem builds with, what each one
  means, and when a set is left uncounted.
- **The rule of measure** is about how large: which sizes a screen may use.

It was first written as the Mukoko Order in March 2026, and became the Bundu Order later that year.
Two texts of the Bundu Order carry the number 5.0.2, and they differ, as set out below.
The seven numbers are the same in both, and so is what each is for, apart from the name for 17. The
rule of measure is in neither: it was set for [the Bundu floor](https://standards.bundu.org/bundu-floor/) in November 2026, and 5.1.0
makes it part of the Order, for every size on a screen.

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

| Number | Domain         | Used when the ecosystem                 | For example                                        |
| ------ | -------------- | --------------------------------------- | -------------------------------------------------- |
| 3      | Stability      | needs a structure that cannot tip over  | Three modes in every app: Musha, Basa, Nhaka       |
| 4      | Foundation     | meets the physical world and its limits | Four governance tiers                              |
| 5      | Ethics         | makes a value judgement                 | Five Ubuntu questions                              |
| 7      | Covenant       | makes a binding commitment              | Seven covenants, seven data layers                 |
| 12     | Federation     | organises a collective (3 × 4)          | Twelve sections of the Manifesto                   |
| 17     | Completeness   | covers the full scope of digital life   | The seventeen mini-apps of Mukoko's first full set |
| 40     | Transformation | personalises, and walks with someone    | Forty interest categories                          |

1. **A count is a seal.** Once a set is sealed in the Order, its count changes only when the founder
   starts a revision.
2. **A set that is still growing is not counted.** It is named as open, and Nyuchi's products are
   open in both texts.

Which sets are sealed is not settled here, because the two texts do not agree. This page holds no
list of its own.

### Two texts of 5.0.2

Both are the founder's, and both are published:

- **The article:** [bundu.org](https://bundu.org/newsroom/the-bundu-order-v5-0-1), dated 5 July 2026 and last edited on 17 November 2026.
- **The canonical file:** [bundu-labs/.github](https://github.com/bundu-labs/.github/blob/main/profile/canonical/BUNDU_ORDER.md), first added on 2 October 2026 as 5.0.0, and
  5.0.2 since 20 November 2026. The Foundation's governance page names this one as canonical.

| Point                    | The article                                                 | The canonical file                                                          |
| ------------------------ | ----------------------------------------------------------- | --------------------------------------------------------------------------- |
| Becoming the Bundu Order | "From today", July 2026                                     | 5.0.0, October 2026                                                         |
| What 5.0.2 changed       | Added the colour architecture and the prime surface ladder  | Recorded the tokens as a proposal, not on the roadmap                       |
| Mini-apps                | Not counted. 17 was the founding set, and the number grows  | Sealed at 17                                                                |
| 17 stands for            | Founding completeness                                       | Completeness                                                                |
| 40 categories            | A commitment: 32 exist and 8 are under evaluation           | Sealed, and all 40 are live                                                 |
| The ecosystem's 3        | Three tiers: the Foundation, Nyuchi Africa, the products    | Three pillars: Bundu, Nyuchi, Mukoko                                        |
| Open sets                | All products and mini-apps                                  | Nyuchi products, Mzizi nodes and rungs, Foundation projects, live countries |
| Sealed only here         | Four sets of seven colours, the 1 + 6 mark, three typefaces | Modes, token pools, data layers, revenue streams, vision stages, and others |
| Colour                   | Four sets of seven, 28 in all                               | Seven minerals and seven heritage tones, 14 in all                          |
| Primes                   | "Prime numbers seal; composite numbers assemble"            | Not stated                                                                  |

They agree on the seven numbers, the seven covenants, the five questions, five pillars and five
principles of Ubuntu, the three sources of truth, the four proposed tokens, and the twelve sections
of the Manifesto.

**Neither text sets a size.** The article's prime surface ladder (2, 3, 5, 7, 11, 13, 17) is the
lightness of a background, and its P13, P7 and P3 are contrast floors. None is a length, so the
ladder does not bear on the rule of measure.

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

| Set                                       | Values                            | Decided                                              |
| ----------------------------------------- | --------------------------------- | ---------------------------------------------------- |
| Unit                                      | 7                                 | Mzizi's radius unit                                  |
| Corners                                   | 5, 7, 12, 14, 17, and a pill      | 2026-12-22, when the smallest moved from 4 to 5      |
| Page margins                              | 17, 28, 35, 42, each a variable   | 2026-12-22: phone, tablet, desktop, and wide desktop |
| Controls on touch                         | 42, as drawn                      | 2026-12-22, lowered from 49                          |
| Hero buttons and calls to action on touch | 49, as drawn, and nothing else is | 2026-12-22                                           |

The control sizes are the height a person sees. The area that responds to a tap is a separate size,
and stays at least 45px on touch, as the Bundu floor sets it. So a control drawn at 42 responds a
little beyond its edge.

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
alone. So **4 and 40 are never sizes**: four governance tiers are right, and a 4px corner or a
40px button is not. And 6 is an allowed size, though it is not one of the seven numbers.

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

| Part                                               | Source                                                                        |
| -------------------------------------------------- | ----------------------------------------------------------------------------- |
| The seven numbers and their domains                | The Mukoko Order 4.0, March 2026; both texts of the Bundu Order 5.0.2         |
| The rule of the open set                           | Both texts of the Bundu Order; they differ on which sets are open             |
| "Biblical mathematical patterns and prime numbers" | Owner, 2026-11-02, in Mzizi's brand guidelines                                |
| Multiples of 3 or 7, or a prime; round up          | Owner, 2026-11-19, with the Bundu floor                                       |
| Every kind of size                                 | Owner, 2026-12-22: "Cover everything"                                         |
| 4 and 40 are counts, never sizes                   | Owner, 2026-12-22: "4 and 40 are for other things not styles and css"         |
| The smallest corner, 5                             | Owner, 2026-12-22: "Make it 5"                                                |
| Page margins from 17 to 42, as variables           | Owner, 2026-12-22; which step goes with which screen was matched in the draft |
| Touch controls at 42, and 49 for hero buttons      | Owner, 2026-12-22: "49 is lowered to 42 49 is only for hero buttons or CTA"   |
| The hairline, and what the rule does not measure   | Drafted for this version, for the owner to confirm                            |

Mzizi's code also cites a Mukoko Order 4.0.2. No text of that version was found, and the canonical
file names 4.0.1 as the version it replaced.

## Changes

- **5.1.0 (proposed, 2026-12-22).** First published on standards.bundu.org. Adds the rule of measure
  and its data file. No count changes.
- **5.0.0 to 5.0.2 (July to November 2026).** The Mukoko Order becomes the Bundu Order, in the two
  texts compared above.
- **4.0 and 4.0.1 (March 2026).** The Mukoko Order.
