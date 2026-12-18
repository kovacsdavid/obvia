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
    addressErrorsSchema,
    addressSchema,
    addressFullSchema,
} from "@/components/modules/address/lib/schemas";
import { userSchema } from "@/components/modules/users/lib/schemas";
import {
    paginatedSuccessResponseSchema,
    successResponseSchema,
} from "@/lib/api/schemas";

const nullableString = z.string().nullable();

export const customerUserInputSchema = z.looseObject({
    id: nullableString,
    name: z.string(),
    contact_name: z.string(),
    email: z.string(),
    phone_number: z.string(),
    status: z.string().optional(),
    customer_type: z.string().optional(),
    billing_address: addressSchema.nullish(),
    mailing_address: addressSchema.nullish(),
});

export const customerFormSchema = z.object(customerUserInputSchema.shape).omit({
    id: true,
});

export const customerSchema = z.looseObject({
    id: z.string(),
    name: z.string(),
    contact_name: nullableString,
    email: nullableString,
    phone_number: nullableString,
    status: z.string(),
    customer_type: z.string(),
    created_by_id: z.string(),
    created_at: z.string(),
    updated_at: z.string(),
    deleted_at: nullableString,
    billing_address: nullableString,
    mailing_address: nullableString,
});

export const customerFullSchema = z.looseObject({
    id: z.string(),
    name: z.string(),
    contact_name: nullableString.optional(),
    email: nullableString.optional(),
    phone_number: nullableString.optional(),
    status: z.string(),
    customer_type: z.string(),
    created_by: userSchema,
    created_at: z.string(),
    updated_at: z.string(),
    deleted_at: nullableString.optional(),
    billing_address: addressFullSchema.nullable().optional(),
    mailing_address: addressFullSchema.nullable().optional(),
});

export const customerErrorsSchema = z.looseObject({
    id: nullableString,
    name: nullableString,
    contact_name: nullableString,
    email: nullableString,
    phone_number: nullableString,
    status: nullableString,
    customer_type: nullableString,
    billing_address: addressErrorsSchema,
    mailing_address: addressErrorsSchema,
});

export const customerFullListSchema = z.array(customerFullSchema);
export const customerResponseSchema = successResponseSchema(customerSchema);
export const customerFullResponseSchema =
    successResponseSchema(customerFullSchema);
export const createCustomerResponseSchema = customerResponseSchema;
export const updateCustomerResponseSchema = customerResponseSchema;
export const deleteCustomerResponseSchema = successResponseSchema(
    z.looseObject({ message: z.string() }),
);
export const paginatedCustomerFullListResponseSchema =
    paginatedSuccessResponseSchema(customerFullListSchema);
