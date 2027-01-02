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
    align(left)[*Feladat*],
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

#let task = json(bytes(sys.inputs.at("payload", default: "[]")))
#let service = task.service

#set table(
  fill: (_, y) => if calc.odd(y) { rgb("F2F2F2") },
  stroke: none,
  inset: 8pt,
)

#v(0.5cm)

#align(center)[
  #text(size: 16pt, weight: "bold")[Feladat adatai]
]

#v(0.5cm)

#table(
  columns: (1fr, 2fr),
  table.header([*Mező*], [*Érték*]),

  ..row("Azonosító", field(task, "id")),
  ..row("Szolgáltatás", field(service, "name")),
  ..row("Leírás", field(task, "description")),
  ..row("Pénznem", field(task, "currency_code")),
  ..row("Munkaóra", field(task, "quantity")),
  ..row("Ár", field(task, "net_unit_price")),
  ..row("Összeg (nettó)", field(task, "net_total_price")),
  ..row("Összeg (bruttó)", field(task, "gross_total_price")),
  ..row("Adó", field(task.tax, "description")),
  ..row("Státusz", field(task, "status")),
  ..row("Prioritás", field(task, "priority")),
  ..row("Határidő", field(task, "due_date")),
  ..row("Létrehozta", user-display(task.created_by)),
  ..row("Létrehozva", field(task, "created_at")),
  ..row("Frissítve", field(task, "updated_at")),
)

#pagebreak(weak: true)
