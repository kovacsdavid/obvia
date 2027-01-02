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

#let tax = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(tax, "owner_profile", default: none), "Adó")

#section("Adó adatai", (
	field(tax, "id"),
	field(tax, "rate"),
	field(tax, "description"),
	field(field(tax, "country", default: none), "name"),
	field(tax, "tax_category"),
	field(tax, "legal_text"),
	field(tax, "reporting_code"),
	field(tax, "status"),
))
#row("Azonosító", field(tax, "id"))
#row("Adókulcs (%)", field(tax, "rate"))
#row("Leírás", field(tax, "description"))
#row("Ország", field(field(tax, "country", default: none), "name"))
#row("Adó kategória", field(tax, "tax_category"))
#row("Jogi szöveg", field(tax, "legal_text"))
#row("Jelentési kód (NAV)", field(tax, "reporting_code"))
#row("Státusz", field(tax, "status"))

#section("Nyilvántartási adatok", (
	user-display(field(tax, "created_by", default: none)),
	field(tax, "created_at"),
	field(tax, "updated_at"),
))
#row("Létrehozta", user-display(field(tax, "created_by", default: none)))
#row("Létrehozva", field(tax, "created_at"))
#row("Frissítve", field(tax, "updated_at"))
