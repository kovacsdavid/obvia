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

#import "document_layout.typ": document, field, row, section, user-display

#let task = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(task, "owner_profile", default: none), "Feladat")

#section("Feladat adatai", (
	field(task, "id"),
	field(field(task, "service", default: none), "name"),
	field(task, "description"),
	field(task, "currency_code"),
	field(task, "quantity"),
	field(task, "net_unit_price"),
	field(task, "net_total_price"),
	field(task, "gross_total_price"),
	field(field(task, "tax", default: none), "description"),
	field(task, "status"),
	field(task, "priority"),
	field(task, "due_date"),
))
#row("Azonosító", field(task, "id"))
#row("Szolgáltatás", field(field(task, "service", default: none), "name"))
#row("Leírás", field(task, "description"))
#row("Pénznem", field(task, "currency_code"))
#row("Munkaóra", field(task, "quantity"))
#row("Ár", field(task, "net_unit_price"))
#row("Összeg (nettó)", field(task, "net_total_price"))
#row("Összeg (bruttó)", field(task, "gross_total_price"))
#row("Adó", field(field(task, "tax", default: none), "description"))
#row("Státusz", field(task, "status"))
#row("Prioritás", field(task, "priority"))
#row("Határidő", field(task, "due_date"))

#section("Nyilvántartási adatok", (
	user-display(field(task, "created_by", default: none)),
	field(task, "created_at"),
	field(task, "updated_at"),
))
#row("Létrehozta", user-display(field(task, "created_by", default: none)))
#row("Létrehozva", field(task, "created_at"))
#row("Frissítve", field(task, "updated_at"))
