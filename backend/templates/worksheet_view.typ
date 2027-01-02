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

#import "document_layout.typ" as layout

// Extract data from json
#let worksheet = json(bytes(sys.inputs.at("payload", default: "{}")))
#let customer = worksheet.customer
#let owner_profile = worksheet.owner_profile
#let tasks = worksheet.tasks
#let materials = worksheet.materials

#let label-font-size = 9pt
#let data-font-size = 9pt
#let table-font-size = 8pt

#show: layout.document.with(
  owner_profile,
  "Munkalap",
  heading: "Munkalap",
  subtitle: "Nyilvántartási és ügyfélkapcsolati adatlap",
  title-size: 18pt,
  header-size: 10pt,
)
#let row = layout.row.with(label-width: 2.8cm, gutter: 0.25cm)
#let section = layout.section.with(title-size: 11pt, before: 0.2cm, after: 0.1cm)

// Helper: show fallback if value is empty or none
#let display-value(value, fallback) = {
  if value == none or value == "" {
    fallback
  } else {
    value
  }
}

#let tax-rate-display(tax) = {
  if tax.is_rate_applicable and layout.has-value(tax.rate) {
    [#tax.rate\%]
  } else {
    [-]
  }
}

#let address-display(address) = {
  if address != none {
    address.display
  } else {
    none
  }
}

// Default table styling
#set table(
  stroke: (paint: rgb("D9D9D9"), thickness: 0.6pt),
  inset: (x: 2pt, y: 4pt),
)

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
    columns: (0.4fr, 2.8fr, 1.2fr, 0.9fr, 3fr, 3fr),
    table.header(
      [#text(size: table-font-size, weight: "bold")[*\#*]],
      [#text(size: table-font-size, weight: "bold")[*Szolgáltatás megnevezése*]],
      [#text(size: table-font-size, weight: "bold")[*Mennyiség*]],
      [#text(size: table-font-size, weight: "bold")[*Adókulcs*]],
      [#text(size: table-font-size, weight: "bold")[*Egységár (nettó / bruttó)*]],
      [#text(size: table-font-size, weight: "bold")[*Összesen (nettó / bruttó)*]],
    ),
    ..for (i, task) in tasks.enumerate() {
      (
        [#text(size: table-font-size)[#(i + 1)]],
        [#text(size: table-font-size)[#display-value(task.service.name, "-")]],
        [#text(size: table-font-size)[#display-value(task.quantity, "-")]],
        [#text(size: table-font-size)[#tax-rate-display(task.tax)]],
        [#text(size: table-font-size)[#display-value(task.net_unit_price, "-") / #display-value(task.gross_unit_price, "-")]],
        [#text(size: table-font-size)[#display-value(task.net_total_price, "-") / #display-value(task.gross_total_price, "-")]],
      )
    },
  )
  ]
  #v(0.25cm)
]
#align(right)[
  #table(
    columns: (4.8cm, 5cm),
    [#text(size: label-font-size, weight: "bold")[Összesen (nettó / bruttó)]],
    [#text(size: data-font-size)[#display-value(worksheet.net_work_cost, "-") / #display-value(worksheet.gross_work_cost, "-")]],
  )
]

#if materials != none and materials.len() > 0 [
  #section("Felhasznált anyagok", materials)
  #block(width: 100%)[
  #table(
    columns: (0.4fr, 2.8fr, 1.2fr, 0.9fr, 3fr, 3fr),
    table.header(
      [#text(size: table-font-size, weight: "bold")[*\#*]],
      [#text(size: table-font-size, weight: "bold")[*Anyag megnevezése*]],
      [#text(size: table-font-size, weight: "bold")[*Mennyiség*]],
      [#text(size: table-font-size, weight: "bold")[*Adókulcs*]],
      [#text(size: table-font-size, weight: "bold")[*Egységár (nettó / bruttó)*]],
      [#text(size: table-font-size, weight: "bold")[*Összesen (nettó / bruttó)*]],
    ),
    ..for (i, material) in materials.enumerate() {
      (
        [#text(size: table-font-size)[#(i + 1)]],
        [#text(size: table-font-size)[#display-value(material.inventory.product.name, "-")]],
        [#text(size: table-font-size)[#display-value(material.quantity, "-")]],
        [#text(size: table-font-size)[#tax-rate-display(material.tax)]],
        [#text(size: table-font-size)[#display-value(material.net_unit_price, "-") / #display-value(material.gross_unit_price, "-")]],
        [#text(size: table-font-size)[#display-value(material.net_total_price, "-") / #display-value(material.gross_total_price, "-")]],
      )
    },
  )
  ]
  #v(0.25cm)
]

#align(right)[
  #table(
    columns: (4.8cm, 5cm),
    [#text(size: label-font-size, weight: "bold")[Összesen (nettó / bruttó)]],
    [#text(size: data-font-size)[#display-value(worksheet.net_material_cost, "-") / #display-value(worksheet.gross_material_cost, "-")]],
  )
]

#align(right)[
  #table(
    columns: (4.8cm, 5cm),
    [#text(size: label-font-size, weight: "bold")[Végösszeg (nettó / bruttó)]],
    [#text(size: data-font-size)[#display-value(worksheet.net_total, "-") / #display-value(worksheet.gross_total, "-")]],
  )
]

