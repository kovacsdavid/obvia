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

// Extract data from json
#let worksheet = json(bytes(sys.inputs.at("payload", default: "{}")))
#let customer = worksheet.customer
#let owner_profile = worksheet.owner_profile
#let tasks = worksheet.tasks
#let materials = worksheet.materials

#let title-font-size = 18pt
#let subtitle-font-size = 10pt
#let section-title-font-size = 11pt
#let label-font-size = 9pt
#let data-font-size = 9pt
#let table-font-size = 8pt
#let header-font-size = 10pt
#let footer-font-size = 9pt
#let signature-font-size = 9pt

// Helper: show fallback if value is empty or none
#let display-value(value, fallback) = {
  if value == none or value == "" {
    fallback
  } else {
    value
  }
}

#let has-value(value) = value != none and value != ""

#let user-display(user) = {
  if (user.last_name == none or user.last_name == "") and (user.first_name == none or user.first_name == "") {
    none
  } else if user.last_name == none or user.last_name == "" {
    display-value(user.first_name)
  } else if user.first_name == none or user.first_name == "" {
    display-value(user.last_name)
  } else {
    user.last_name + " " + user.first_name
  }
}

#let address-display(address) = {
  if address != none {
    address.display
  } else {
    none
  }
}

// Page setup: margins, page numbering, header and footer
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
          "Beállítások / Saját adatok / Név"
        )
      ]],
      align(right)[#text(header-font-size)[Munkalap]],
    )
    #line(length: 100%)
  ],
  footer: [
    #line(length: 100%)
    #grid(
      columns: (1fr, auto),
      align(left)[#text(footer-font-size, fill: rgb("000000"))[
        #display-value(owner_profile.website, "Beállítások / Saját adatok / Weboldal")]
      ],
      align(right)[#text(footer-font-size, fill: rgb("000000"))[
        #display-value(address-display(owner_profile.billing_address), "Beállítások / Saját adatok / Számlázási cím")]
      ]
    )
  ],
)


// Helper: render a two-column label/value row
#let row(label, value) = [
  #if has-value(value) {
    grid(
      columns: (2.8cm, 1fr),
      gutter: 0.25cm,
      [#text(size: label-font-size, weight: "bold")[#label:]],
      [#text(size: data-font-size)[#value]],
    )
  }
]

// Helper: render a gray section heading block
#let section(title, values) = [
  #if values.any(has-value) {
    v(0.2cm)
    block(
      fill: rgb("EAEAEA"),
      inset: (x: 10pt, y: 6pt),
      radius: 4pt,
      width: 100%,
    )[
      #text(size: section-title-font-size, weight: "bold")[#title]
    ]
    v(0.1cm)
  }
]

// Default table styling
#set table(
  stroke: (paint: rgb("D9D9D9"), thickness: 0.6pt),
  inset: (x: 2pt, y: 4pt),
)

// Document title
#align(center)[
  #text(size: title-font-size, weight: "bold")[Munkalap]
]

#v(0.2cm)

// Subtitle
#align(center)[
  #text(subtitle-font-size, fill: rgb("000000"))[
    Nyilvántartási és ügyfélkapcsolati adatlap
  ]
]

#v(0.6cm)

// Worksheet details, costs, and operational sections
#grid(
  columns: (1fr, 1fr),
  gutter: 0.8cm,
  [
    #section("Munkalap adatai", (
      worksheet.display_id,
      worksheet.description,
      worksheet.status,
      worksheet.net_material_cost,
      worksheet.gross_material_cost,
      worksheet.net_work_cost,
      worksheet.gross_work_cost,
    ))

    #row("Munkalap azonosító", worksheet.display_id)
    #row("Leírás", worksheet.description)
    #row("Állapot", worksheet.status)
    #row("Nettó anyagköltség", worksheet.net_material_cost)
    #row("Bruttó anyagköltség", worksheet.gross_material_cost)
    #row("Nettó munkadíj", worksheet.net_work_cost)
    #row("Bruttó munkadíj", worksheet.gross_work_cost)
  ],
  [
    #section("Ügyfél adatai", (
      customer.id,
      customer.name,
      customer.contact_name,
      customer.email,
      customer.phone_number,
      customer.customer_type,
      customer.status,
      address-display(customer.billing_address),
      address-display(customer.mailing_address),
    ))

    #row("Ügyfél azonosító", customer.id)
    #row("Ügyfél neve", customer.name)
    #row("Kapcsolattartó neve", customer.contact_name)
    #row("E-mail cím", customer.email)
    #row("Telefonszám", customer.phone_number)
    #row("Ügyféltípus", customer.customer_type)
    #row("Állapot", customer.status)
    #row("Számlázás cím", address-display(customer.billing_address))
    #row("Levelezési cím", address-display(customer.mailing_address))
  ],
)


#if tasks != none and tasks.len() > 0 [
  #section("Elvégzett szolgáltatások", tasks)
  #block(width: 100%)[
  #table(
    columns: (0.4fr, 2.8fr, 1.2fr, 1.5fr, 1.5fr, 1.5fr),
    table.header(
      [#text(size: table-font-size, weight: "bold")[*\#*]],
      [#text(size: table-font-size, weight: "bold")[*Szolgáltatás megnevezése*]],
      [#text(size: table-font-size, weight: "bold")[*Mennyiség*]],
      [#text(size: table-font-size, weight: "bold")[*Egységár (nettó)*]],
      [#text(size: table-font-size, weight: "bold")[*Összesen (nettó)*]],
      [#text(size: table-font-size, weight: "bold")[*Összesen (bruttó)*]],
    ),
    ..for (i, task) in tasks.enumerate() {
      (
        [#text(size: table-font-size)[#(i + 1)]],
        [#text(size: table-font-size)[#display-value(task.service.name, "-")]],
        [#text(size: table-font-size)[#display-value(task.quantity, "-")]],
        [#text(size: table-font-size)[#display-value(task.price, "-")]],
        [#text(size: table-font-size)[#display-value(task.net_total_price, "-")]],
        [#text(size: table-font-size)[#display-value(task.gross_total_price, "-")]],
      )
    },
  )
  ]
  #v(0.25cm)
]

#if materials != none and materials.len() > 0 [
  #section("Felhasznált anyagok", materials)
  #block(width: 100%)[
  #table(
    columns: (0.4fr, 2.8fr, 1.2fr, 1.5fr, 1.5fr, 1.5fr),
    table.header(
      [#text(size: table-font-size, weight: "bold")[*\#*]],
      [#text(size: table-font-size, weight: "bold")[*Anyag megnevezése*]],
      [#text(size: table-font-size, weight: "bold")[*Mennyiség*]],
      [#text(size: table-font-size, weight: "bold")[*Egységár (nettó)*]],
      [#text(size: table-font-size, weight: "bold")[*Összesen (nettó)*]],
      [#text(size: table-font-size, weight: "bold")[*Összesen (bruttó)*]],
    ),
    ..for (i, material) in materials.enumerate() {
      (
        [#text(size: table-font-size)[#(i + 1)]],
        [#text(size: table-font-size)[#display-value(material.inventory.product.name, "-")]],
        [#text(size: table-font-size)[#display-value(material.quantity, "-")]],
        [#text(size: table-font-size)[#display-value(material.unit_price, "-")]],
        [#text(size: table-font-size)[#display-value(material.net_total_price, "-")]],
        [#text(size: table-font-size)[#display-value(material.gross_total_price, "-")]],
      )
    },
  )
  ]
  #v(0.25cm)
]

#align(right)[
  #table(
    columns: (4.8cm, 2.3cm),
    [#text(size: label-font-size, weight: "bold")[Szolgáltatások összesen (nettó)]], [#text(size: data-font-size)[#display-value(worksheet.net_work_cost, "-")]],
    [#text(size: label-font-size, weight: "bold")[Anyagköltség (nettó)]], [#text(size: data-font-size)[#display-value(worksheet.net_material_cost, "-")]],
    [#text(size: label-font-size, weight: "bold")[Végösszeg (nettó)]], [#text(size: data-font-size)[#display-value(worksheet.net_total, "-")]],
  )
]

#align(right)[
  #table(
    columns: (4.8cm, 2.3cm),
    [#text(size: label-font-size, weight: "bold")[Anyagköltség (bruttó)]], [#text(size: data-font-size)[#display-value(worksheet.gross_material_cost, "-")]],
    [#text(size: label-font-size, weight: "bold")[Szolgáltatások összesen (bruttó)]], [#text(size: data-font-size)[#display-value(worksheet.gross_work_cost, "-")]],
    [#text(size: label-font-size, weight: "bold")[Végösszeg (bruttó)]], [#text(size: data-font-size)[#display-value(worksheet.gross_total, "-")]],
  )
]

#v(1cm)

#block(breakable: false)[
  #grid(
    columns: (1fr, 1fr),
    gutter: 1.5cm,
    [
      #v(0.1cm)
      #line(length: 100%)
      #align(center)[#text(signature-font-size)[Szerviz aláírása]]
    ],
    [
      #v(0.1cm)
      #line(length: 100%)
      #align(center)[#text(signature-font-size)[Ügyfél aláírása]]
    ],
  )
]

