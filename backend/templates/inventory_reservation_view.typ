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

#let reservation = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(reservation, "owner_profile", default: none), "Készletfoglalás")

#section("Készletfoglalás adatai", (
	field(reservation, "id"),
	field(field(reservation, "inventory", default: none), "id"),
	field(reservation, "quantity"),
	field(reservation, "reference_type"),
	field(reservation, "reference_id"),
	field(reservation, "reserved_until"),
	field(reservation, "status"),
))
#row("Azonosító", field(reservation, "id"))
#row("Raktárkészlet", field(field(reservation, "inventory", default: none), "id"))
#row("Mennyiség", field(reservation, "quantity"))
#row("Hivatkozás típusa", field(reservation, "reference_type"))
#row("Hivatkozás azonosító", field(reservation, "reference_id"))
#row("Lefoglalva eddig", field(reservation, "reserved_until"))
#row("Státusz", field(reservation, "status"))

#section("Nyilvántartási adatok", (
	user-display(field(reservation, "created_by", default: none)),
	field(reservation, "created_at"),
	field(reservation, "updated_at"),
))
#row("Létrehozta", user-display(field(reservation, "created_by", default: none)))
#row("Létrehozva", field(reservation, "created_at"))
#row("Módosítva", field(reservation, "updated_at"))
