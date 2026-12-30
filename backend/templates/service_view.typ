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

#set page(
  header: grid(
    columns: (1fr, 1fr),
    align(left)[*Szolgáltatás*],
    align(right)[https://obvia.hu],
  ),
  numbering: "1/1",
)

#let row(label, value) = ([*#label*], [#value])

#let field(obj, key, default: "-") = {
  let value = obj.at(key, default: none)
  if value == none or value == "" { default } else { value }
}

#let user-display(user) = {
  if user.last_name == none {
    display-value(user.first_name)
  } else if user.first_name == none {
    display-value(user.last_name)
  } else {
    user.last_name + " " + user.first_name
  }
}

#let service = json(bytes(sys.inputs.at("payload", default: "[]")))
#let default_tax = service.default_tax
#let currency = service.currency

#set table(
  fill: (_, y) => if calc.odd(y) { rgb("F2F2F2") },
  stroke: none,
  inset: 8pt,
)

#v(0.5cm)

#align(center)[
  #text(size: 16pt, weight: "bold")[Szolgáltatás adatai]
]

#v(0.5cm)

#table(
  columns: (1fr, 2fr),
  table.header([*Mező*], [*Érték*]),

  ..row("Azonosító", field(service, "id")),
  ..row("Megnevezés", field(service, "name")),
  ..row("Leírás", field(service, "description")),
  ..row("Alapértelmezett ár", field(service, "default_price")),
  ..row("Alapértelmezett adózás", if service.default_tax == none { "-" } else { field(service.default_tax, "description") }),
  ..row("Alapértelmezett pénznem", field(service, "currency")),
  ..row("Státusz", field(service, "status")),
  ..row("Létrehozta", user-display(service.created_by)),
  ..row("Létrehozva", field(service, "created_at")),
  ..row("Frissítve", field(service, "updated_at")),
)

#pagebreak(weak: true)
