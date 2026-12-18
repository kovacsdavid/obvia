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
    inventoryMovementErrorSchema,
    inventoryMovementSchema,
    inventoryMovementFullSchema,
    inventoryMovementFullListSchema,
    inventoryMovementResponseSchema,
    inventoryMovementFullResponseSchema,
    createInventoryMovementResponseSchema,
    deleteInventoryMovementResponseSchema,
    paginatedInventoryMovementFullListResponseSchema,
} from "./schemas";

export const isInventoryMovementError = schemaGuard(
    inventoryMovementErrorSchema,
);
export const isInventoryMovement = schemaGuard(inventoryMovementSchema);
export const isInventoryMovementFull = schemaGuard(inventoryMovementFullSchema);
export const isInventoryMovementFullList = schemaGuard(
    inventoryMovementFullListSchema,
);
export const isInventoryMovementResponse = schemaGuard(
    inventoryMovementResponseSchema,
);
export const isInventoryMovementFullResponse = schemaGuard(
    inventoryMovementFullResponseSchema,
);
export const isCreateInventoryMovementResponse = schemaGuard(
    createInventoryMovementResponseSchema,
);
export const isDeleteInventoryMovementResponse = schemaGuard(
    deleteInventoryMovementResponseSchema,
);
export const isPaginatedInventoryMovementFullListResponse = schemaGuard(
    paginatedInventoryMovementFullListResponseSchema,
);
