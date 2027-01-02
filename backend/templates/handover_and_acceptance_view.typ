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

// Extract data from JSON
#let handover = json(bytes(sys.inputs.at("payload", default: "{}")))
#let customer = handover.customer
#let owner_profile = handover.owner_profile

#let title-font-size = 12pt
#let subtitle-font-size = 10pt
#let section-title-font-size = 10pt
#let label-font-size = 9pt
#let data-font-size = 9pt
#let header-font-size = 9pt
#let footer-font-size = 9pt
#let signature-font-size = 9pt

#let display-value(value, fallback: "-") = {
  if value == none or value == "" {
    fallback
  } else {
    value
  }
}

#let has-value(value) = value != none and value != ""

#let address-display(address) = {
  if address == none {
    none
  } else {
    address.display
  }
}

#let user-display(user) = {
  if (user.last_name == none or user.last_name == "") and (user.first_name == none or user.first_name == "") {
    none
  } else if user.last_name == none or user.last_name == "" {
    user.first_name
  } else if user.first_name == none or user.first_name == "" {
    user.last_name
  } else {
    user.last_name + " " + user.first_name
  }
}

#set page(
  margin: (top: 2cm, bottom: 2cm, left: 2cm, right: 2cm),
  numbering: "1 / 1",
  header: [
    #grid(
      columns: (1fr, auto),
      align(left)[#text(header-font-size)[
        #display-value(
          if owner_profile.name == "" {
            owner_profile.email
          } else if owner_profile.email == "" {
            owner_profile.name
          } else {
            owner_profile.name + " <" + owner_profile.email + ">"
          },
          fallback: "Beállítások / Saját adatok / Név",
        )
      ]],
      align(right)[#text(header-font-size)[Átadás-átvételi adatlap]],
    )
    #line(length: 100%)
  ],
  footer: [
    #line(length: 100%)
    #grid(
      columns: (1fr, auto),
      align(left)[#text(footer-font-size, fill: rgb("000000"))[
        #display-value(
          owner_profile.website,
          fallback: "Beállítások / Saját adatok / Weboldal",
        )
      ]],
      align(right)[#text(footer-font-size, fill: rgb("000000"))[
        #display-value(
          address-display(owner_profile.billing_address),
          fallback: "Beállítások / Saját adatok / Számlázási cím",
        )
      ]],
    )
  ],
)

#let row(label, value) = [
  #if has-value(value) {
    grid(
      columns: (2.8cm, 1fr),
      gutter: 0.35cm,
      [#text(size: label-font-size, weight: "bold")[#label:]],
      [#text(data-font-size)[#value]],
    )
  }
]

#let section(title, values) = [
  #if values.any(has-value) {
    v(0.35cm)
    block(
      fill: rgb("EAEAEA"),
      inset: (x: 10pt, y: 6pt),
      radius: 4pt,
      width: 100%,
    )[
      #text(size: section-title-font-size, weight: "bold")[#title]
    ]
    v(0.2cm)
  }
]

#align(center)[
  #text(size: title-font-size, weight: "bold")[Átadás-átvételi adatlap]
]

#v(0.2cm)

#align(center)[
  #text(subtitle-font-size)[Átvételi és ügyfélkapcsolati adatok]
]

#v(0.6cm)

#grid(
  columns: (1fr, 1fr),
  gutter: 0.8cm,
  [
    #section("Átvétel adatai", (
      handover.display_id,
      handover.received_at,
      user-display(handover.accepted_by),
    ))

    #row("Azonosító", handover.display_id)
    #row("Átvétel időpontja", handover.received_at)
    #row("Átvevő", user-display(handover.accepted_by))

    #section("Átvett eszköz adatai", (
      handover.item,
      handover.item_identifier_type,
      handover.item_identifier_value,
      handover.reported_issue,
      handover.condition_at_receipt,
      if handover.included_accessories == none or handover.included_accessories.len() == 0 {
        none
      } else {
        handover.included_accessories.join(", ")
      },
    ))

    #row("Eszköz", handover.item)
    #row("Azonosító típusa", handover.item_identifier_type)
    #row("Azonosító", handover.item_identifier_value)
    #row("Bejelentett hiba", handover.reported_issue)
    #row("Állapot átvételkor", handover.condition_at_receipt)
    #row(
      "Átadott tartozékok",
      if handover.included_accessories == none or handover.included_accessories.len() == 0 {
        none
      } else {
        handover.included_accessories.join(", ")
      },
    )

    #section("Engedélyezett munkák", (
      handover.authorized_work,
      handover.repair_limit,
      handover.terms_version,
    ))

    #row("Engedélyezett munka", handover.authorized_work)
    #row("Javítási értékhatár", handover.repair_limit)
    #row("Feltételek verziója", handover.terms_version)

    #block(breakable: false)[
      #section("Nyilvántartási adatok", (handover.created_at,))
      #row("Létrehozva", handover.created_at)
    ]

  ],
  [
    #section("Ügyfél adatai", (
      customer.id,
      customer.name,
      customer.contact_name,
      customer.email,
      customer.phone_number,
      customer.customer_type,
      address-display(customer.billing_address),
      address-display(customer.mailing_address),
    ))

    #row("Ügyfél azonosító", customer.id)
    #row("Ügyfél neve", customer.name)
    #row("Kapcsolattartó neve", customer.contact_name)
    #row("E-mail cím", customer.email)
    #row("Telefonszám", customer.phone_number)
    #row("Ügyféltípus", customer.customer_type)
    #row("Számlázási cím", address-display(customer.billing_address))
    #row("Levelezési cím", address-display(customer.mailing_address))
  ],
)

#v(0.8cm)

#grid(
  columns: (1fr, 1fr),
  gutter: 1.5cm,
  [
    #v(1.2cm)
    #line(length: 100%)
    #align(center)[#text(signature-font-size)[Átvevő aláírása]]
  ],
  [
    #v(1.2cm)
    #line(length: 100%)
    #align(center)[#text(signature-font-size)[Ügyfél aláírása]]
  ],
)
