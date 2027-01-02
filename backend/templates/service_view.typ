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

#let service = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(service, "owner_profile", default: none), "Szolgáltatás")

#section("Szolgáltatás adatai", (
	field(service, "id"),
	field(service, "name"),
	field(service, "description"),
	field(service, "default_price"),
	field(field(service, "default_tax", default: none), "description"),
	field(service, "currency"),
	field(service, "status"),
))
#row("Azonosító", field(service, "id"))
#row("Megnevezés", field(service, "name"))
#row("Leírás", field(service, "description"))
#row("Alapértelmezett ár", field(service, "default_price"))
#row("Alapértelmezett adózás", field(field(service, "default_tax", default: none), "description"))
#row("Alapértelmezett pénznem", field(service, "currency"))
#row("Státusz", field(service, "status"))

#section("Nyilvántartási adatok", (
	user-display(field(service, "created_by", default: none)),
	field(service, "created_at"),
	field(service, "updated_at"),
))
#row("Létrehozta", user-display(field(service, "created_by", default: none)))
#row("Létrehozva", field(service, "created_at"))
#row("Frissítve", field(service, "updated_at"))
