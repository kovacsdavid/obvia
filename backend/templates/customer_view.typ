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

#let customer = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(customer, "owner_profile", default: none), "Vevő")

#section("Vevő adatai", (
	field(customer, "id"),
	field(customer, "name"),
	field(customer, "customer_type"),
	field(customer, "contact_name"),
	field(customer, "email"),
	field(customer, "phone_number"),
	field(customer, "status"),
))
#row("Azonosító", field(customer, "id"))
#row("Név", field(customer, "name"))
#row("Típus", field(customer, "customer_type"))
#row("Kapcsolattartó neve", field(customer, "contact_name"))
#row("E-mail cím", field(customer, "email"))
#row("Telefonszám", field(customer, "phone_number"))
#row("Státusz", field(customer, "status"))

#section("Nyilvántartási adatok", (
	user-display(field(customer, "created_by", default: none)),
	field(customer, "created_at"),
	field(customer, "updated_at"),
))
#row("Létrehozta", user-display(field(customer, "created_by", default: none)))
#row("Létrehozva", field(customer, "created_at"))
#row("Frissítve", field(customer, "updated_at"))
