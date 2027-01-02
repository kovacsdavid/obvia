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

#let inventory = json(bytes(sys.inputs.at("payload", default: "{}")))
#show: document.with(field(inventory, "owner_profile", default: none), "Raktárkészlet")

#section("Raktárkészlet adatai", (
	field(inventory, "id"),
	field(field(inventory, "product", default: none), "name"),
	field(field(inventory, "warehouse", default: none), "name"),
	field(inventory, "quantity_on_hand"),
	field(inventory, "quantity_reserved"),
	field(inventory, "quantity_available"),
	field(inventory, "minimum_stock"),
	field(inventory, "maximum_stock"),
	field(inventory, "status"),
	field(inventory, "currency"),
))
#row("Azonosító", field(inventory, "id"))
#row("Termék", field(field(inventory, "product", default: none), "name"))
#row("Raktár", field(field(inventory, "warehouse", default: none), "name"))
#row("Készlet (raktáron)", field(inventory, "quantity_on_hand"))
#row("Foglalt", field(inventory, "quantity_reserved"))
#row("Rendelkezésre álló", field(inventory, "quantity_available"))
#row("Minimum készlet", field(inventory, "minimum_stock"))
#row("Maximum készlet", field(inventory, "maximum_stock"))
#row("Státusz", field(inventory, "status"))
#row("Pénznem", field(inventory, "currency"))

#section("Nyilvántartási adatok", (
	user-display(field(inventory, "created_by", default: none)),
	field(inventory, "created_at"),
	field(inventory, "updated_at"),
))
#row("Létrehozta", user-display(field(inventory, "created_by", default: none)))
#row("Létrehozva", field(inventory, "created_at"))
#row("Frissítve", field(inventory, "updated_at"))
