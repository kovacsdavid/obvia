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

import { z } from "zod";
import {
    paginatedSuccessResponseSchema,
    successResponseSchema,
} from "@/lib/api/schemas";
import { currencySchema } from "@/components/modules/currencies/lib/schemas";
import { productFullSchema } from "@/components/modules/products/lib/schemas";
import { warehouseFullSchema } from "@/components/modules/warehouses/lib/schemas";
import { userSchema } from "@/components/modules/users/lib/schemas";

const nullableString = z.string().nullable();

export const inventoryUserInputSchema = z.looseObject({
    id: nullableString,
    product_id: z.string(),
    warehouse_id: z.string(),
    minimum_stock: z.string(),
    maximum_stock: z.string(),
    currency_code: z.string(),
    status: z.string(),
});

export const inventoryFormSchema = z
    .object(inventoryUserInputSchema.shape)
    .omit({ id: true, minimum_stock: true, maximum_stock: true });

export const inventoryErrorSchema = z.looseObject({
    id: nullableString,
    product_id: nullableString,
    warehouse_id: nullableString,
    minimum_stock: nullableString,
    maximum_stock: nullableString,
    currency_code: nullableString,
    status: nullableString,
});

export const inventorySchema = z.looseObject({
    id: z.string(),
    product_id: z.string(),
    warehouse_id: z.string(),
    quantity_on_hand: z.string(),
    quantity_reserved: z.string(),
    quantity_available: z.string(),
    minimum_stock: nullableString,
    maximum_stock: nullableString,
    currency_code: z.string(),
    status: z.string(),
    created_by_id: z.string(),
    created_at: z.string(),
    updated_at: z.string(),
    deleted_at: nullableString,
});

export const inventoryFullSchema = z.looseObject({
    id: z.string(),
    product: productFullSchema,
    warehouse: warehouseFullSchema,
    quantity_on_hand: z.string(),
    quantity_reserved: z.string(),
    quantity_available: z.string(),
    currency: currencySchema,
    status: z.string(),
    created_by: userSchema,
    created_at: z.string(),
    updated_at: z.string(),
    minimum_stock: nullableString.optional(),
    maximum_stock: nullableString.optional(),
    deleted_at: nullableString.optional(),
});
export const inventoryFullListSchema = z.array(inventoryFullSchema);
export const inventoryResponseSchema = successResponseSchema(inventorySchema);
export const inventoryFullResponseSchema =
    successResponseSchema(inventoryFullSchema);
export const createInventoryResponseSchema = inventoryResponseSchema;
export const updateInventoryResponseSchema = inventoryResponseSchema;
export const deleteInventoryResponseSchema = successResponseSchema(
    z.looseObject({ message: z.string() }),
);
export const paginatedInventoryFullListResponseSchema =
    paginatedSuccessResponseSchema(inventoryFullListSchema);
