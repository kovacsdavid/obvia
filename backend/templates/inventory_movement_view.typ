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

#let movement = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(movement, "owner_profile", default: none), "Készletmozgás")

#section("Készletmozgás adatai", (
	field(movement, "id"),
	field(field(movement, "inventory", default: none), "id"),
	field(movement, "movement_type"),
	field(movement, "quantity"),
	field(movement, "net_unit_price"),
	field(movement, "net_total_price"),
	field(movement, "gross_total_price"),
	field(field(movement, "tax", default: none), "description"),
	field(movement, "movement_date"),
	field(movement, "reference_type"),
	field(movement, "reference_id"),
))
#row("Azonosító", field(movement, "id"))
#row("Raktárkészlet", field(field(movement, "inventory", default: none), "id"))
#row("Típus", field(movement, "movement_type"))
#row("Mennyiség", field(movement, "quantity"))
#row("Egységár", field(movement, "net_unit_price"))
#row("Összeg (nettó)", field(movement, "net_total_price"))
#row("Összeg (bruttó)", field(movement, "gross_total_price"))
#row("Adó", field(field(movement, "tax", default: none), "description"))
#row("Mozgás dátuma", field(movement, "movement_date"))
#row("Hivatkozás típusa", field(movement, "reference_type"))
#row("Hivatkozás azonosító", field(movement, "reference_id"))

#section("Nyilvántartási adatok", (
	user-display(field(movement, "created_by", default: none)),
	field(movement, "created_at"),
))
#row("Létrehozta", user-display(field(movement, "created_by", default: none)))
#row("Létrehozva", field(movement, "created_at"))
