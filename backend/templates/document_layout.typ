/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2026 Kovács Dávid <kapcsolat@kovacsdavid.dev>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published
 * by the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

#let document-title-font-size = 12pt
#let section-title-font-size = 10pt
#let row-label-font-size = 9pt
#let row-value-font-size = 9pt
#let header-font-size = 9pt
#let footer-font-size = 9pt

#let field(object, key, default: none) = {
  let value = if object == none { none } else { object.at(key, default: none) }
  if value == none or value == "" { default } else { value }
}

#let has-value(value) = value != none and value != ""

#let user-display(user) = {
  let last = field(user, "last_name", default: "")
  let first = field(user, "first_name", default: "")
  let name = (last, first).filter(part => part != "").join(" ")
  if name == none or name == "" { none } else { name }
}

#let document(owner, title, heading: none, subtitle: none, title-size: document-title-font-size, header-size: header-font-size, body) = {
  let name = field(owner, "name", default: "")
  let email = field(owner, "email", default: "")
  let identity = if name == "" { email } else if email == "" { name } else { name + " <" + email + ">" }
  let address = field(owner, "billing_address", default: none)
  set page(
    margin: (top: 2cm, bottom: 2cm, left: 2cm, right: 2cm),
    numbering: "1 / 1",
    header: [
      #grid(
        columns: (1fr, auto),
        align(left)[#text(header-size)[#if identity == "" { "Beállítások / Saját adatok / Név" } else { identity }]],
        align(right)[#text(header-size)[#title]],
      )
      #line(length: 100%)
    ],
    footer: [
      #line(length: 100%)
      #grid(
        columns: (1fr, auto),
        align(left)[#text(footer-font-size, fill: rgb("000000"))[#field(owner, "website", default: "Beállítások / Saját adatok / Weboldal")]],
        align(right)[#text(footer-font-size, fill: rgb("000000"))[#field(address, "display", default: "Beállítások / Saját adatok / Számlázási cím")]],
      )
    ],
  )
  align(center)[#text(size: title-size, weight: "bold")[#if heading == none { [#title adatai] } else { heading }]]
  if subtitle != none {
    v(0.2cm)
    align(center)[#text(size: 10pt)[#subtitle]]
  }
  v(0.6cm)
  body
}

#let section(title, values, title-size: section-title-font-size, before: 0.35cm, after: 0.2cm) = [
  #if values.any(has-value) {
    v(before)
    block(fill: rgb("EAEAEA"), inset: (x: 10pt, y: 6pt), radius: 4pt, width: 100%)[
      #text(size: title-size, weight: "bold")[#title]
    ]
    v(after)
  }
]

#let row(label, value, label-width: 5cm, gutter: 0.35cm) = [
  #if has-value(value) {
    grid(
      columns: (label-width, 1fr),
      gutter: gutter,
      [#text(size: row-label-font-size, weight: "bold")[#label:]],
      [#text(size: row-value-font-size)[#value]],
    )
  }
]
