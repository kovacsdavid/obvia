/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2025 Kovács Dávid <kapcsolat@kovacsdavid.dev>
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

import { schemaGuard } from "@/lib/api/schemas";
import {
    createWarehouseResponseSchema,
    deleteWarehouseResponseSchema,
    paginatedWarehouseFullListResponseSchema,
    updateWarehouseResponseSchema,
    warehouseErrorSchema,
    warehouseFullListSchema,
    warehouseFullResponseSchema,
    warehouseFullSchema,
    warehouseResponseSchema,
    warehouseSchema,
} from "./schemas";

export const isWarehouseError = schemaGuard(warehouseErrorSchema);
export const isCreateWarehouseResponse = schemaGuard(
    createWarehouseResponseSchema,
);
export const isUpdateWarehouseResponse = schemaGuard(
    updateWarehouseResponseSchema,
);
export const isDeleteWarehouseResponse = schemaGuard(
    deleteWarehouseResponseSchema,
);
export const isWarehouseFull = schemaGuard(warehouseFullSchema);
export const isWarehouseFullResponse = schemaGuard(warehouseFullResponseSchema);
export const isWarehouseFullList = schemaGuard(warehouseFullListSchema);
export const isPaginatedWarehouseFullListResponse = schemaGuard(
    paginatedWarehouseFullListResponseSchema,
);
export const isWarehouse = schemaGuard(warehouseSchema);
export const isWarehouseResponse = schemaGuard(warehouseResponseSchema);
