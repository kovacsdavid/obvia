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

#let product = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(product, "owner_profile", default: none), "Termék")

#section("Termék adatai", (
	field(product, "id"),
	field(product, "name"),
	field(product, "description"),
	field(product, "unit_of_measure"),
	field(product, "status"),
))
#row("Azonosító", field(product, "id"))
#row("Név", field(product, "name"))
#row("Leírás", field(product, "description"))
#row("Mértékegység", field(product, "unit_of_measure"))
#row("Státusz", field(product, "status"))

#section("Nyilvántartási adatok", (
	user-display(field(product, "created_by", default: none)),
	field(product, "created_at"),
	field(product, "updated_at"),
))
#row("Létrehozta", user-display(field(product, "created_by", default: none)))
#row("Létrehozva", field(product, "created_at"))
#row("Frissítve", field(product, "updated_at"))
