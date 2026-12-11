# Localisation and accessibility

Every screen of NØNOS readable in the language of the user and usable without a
mouse, with a screen reader, at any text size. Rows O-T1 to O-T8 in
[the release rows](../release/0.9.4/os-apps.md).

## Localisation

- Strings live in the catalogue of the toolkit, never in application code; a
  string without a catalogue entry fails the build.
- The workflow: English is the source; each language is a reviewed
  catalogue file; a missing translation shows English, never a key.
- Languages in order: English, Spanish, French, German, Portuguese,
  Chinese, Japanese, Arabic, Russian, Hindi.
- Right-to-left: layout mirrors through the design system direction
  token; screenshots of every screen in Arabic are reviewed.
- Input: every keyboard layout the user can name at setup; input methods
  for Chinese, Japanese and Korean with candidate windows.
- Dates, numbers and currencies formatted per locale by the toolkit.

## Accessibility

- Keyboard: every control reachable and operable by keyboard, with a
  visible focus ring; tested by a script that tabs through every screen.
- Screen reader: every widget exposes its role, name and state to the
  accessibility tree; a screen reader capsule reads it aloud through the
  the text of the engine to speech.
- Contrast: at least 4.5:1 for text, checked from booted screenshots by a
  tool that measures each text run against its background.
- Text scaling to 200% with no clipped or overlapping text.
- Reduced motion: the City, the terminal and every transition honour one
  setting.

All of it is built in the design system ([city.md](city.md)), so an
application gets it by using the components of the toolkit.
