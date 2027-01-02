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

#let warehouse = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(warehouse, "owner_profile", default: none), "Raktár")

#section("Raktár adatai", (
	field(warehouse, "id"),
	field(warehouse, "name"),
	field(warehouse, "contact_name"),
	field(warehouse, "contact_phone"),
	field(warehouse, "status"),
))
#row("Azonosító", field(warehouse, "id"))
#row("Név", field(warehouse, "name"))
#row("Kapcsolattartó neve", field(warehouse, "contact_name"))
#row("Kapcsolattartó telefonszáma", field(warehouse, "contact_phone"))
#row("Státusz", field(warehouse, "status"))

#section("Nyilvántartási adatok", (
	user-display(field(warehouse, "created_by", default: none)),
	field(warehouse, "created_at"),
	field(warehouse, "updated_at"),
))
#row("Létrehozta", user-display(field(warehouse, "created_by", default: none)))
#row("Létrehozva", field(warehouse, "created_at"))
#row("Frissítve", field(warehouse, "updated_at"))
