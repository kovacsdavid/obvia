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

import {
    type CreateServiceResponse,
    type DeleteServiceResponse,
    type PaginatedServiceFullListResponse,
    type ServiceError,
    type ServiceFullResponse,
    type ServiceResponse,
    type ServiceUserInput,
    type UpdateServiceResponse,
} from "@/components/modules/services/lib/interface.ts";
import {
    isSelectOptionListResponse,
    type SelectOptionListResponse,
} from "@/lib/interface.ts";
import {
    isCreateServiceResponse,
    isDeleteServiceResponse,
    isPaginatedServiceFullListResponse,
    isServiceError,
    isServiceFullResponse,
    isServiceResponse,
    isUpdateServiceResponse,
} from "@/components/modules/services/lib/guards.ts";
import { apiRequest } from "@/lib/api/request";
import type { ApiResult } from "@/lib/api/types";

export async function create(
    input: ServiceUserInput,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<CreateServiceResponse, ServiceError>> {
    return apiRequest(`/api/services/create`, {
        method: "POST",
        token,
        signal,
        guard: isCreateServiceResponse,
        formErrorGuard: isServiceError,
        body: input,
    });
}

export async function update(
    input: ServiceUserInput,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<UpdateServiceResponse, ServiceError>> {
    return apiRequest(`/api/services/update`, {
        method: "PUT",
        token,
        signal,
        guard: isUpdateServiceResponse,
        formErrorGuard: isServiceError,
        body: input,
    });
}

export async function list(
    query: string | null,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<PaginatedServiceFullListResponse>> {
    const uri =
        query === null ? `/api/services/list` : `/api/services/list?q=${query}`;
    return apiRequest(uri, {
        method: "GET",
        token,
        signal,
        guard: isPaginatedServiceFullListResponse,
    });
}

export async function get_full(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<ServiceFullResponse>> {
    return apiRequest(`/api/services/get_full?uuid=${uuid}`, {
        method: "GET",
        token,
        signal,
        guard: isServiceFullResponse,
    });
}

export async function get(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<ServiceResponse>> {
    return apiRequest(`/api/services/get?uuid=${uuid}`, {
        method: "GET",
        token,
        signal,
        guard: isServiceResponse,
    });
}

export async function deleteItem(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<DeleteServiceResponse>> {
    return apiRequest(`/api/services/delete?uuid=${uuid}`, {
        method: "DELETE",
        token,
        signal,
        guard: isDeleteServiceResponse,
    });
}

export async function select_list(
    list: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<SelectOptionListResponse>> {
    return apiRequest(`/api/services/select_list?list=${list}`, {
        method: "GET",
        token,
        signal,
        guard: isSelectOptionListResponse,
    });
}

export async function print(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<Uint8Array<ArrayBuffer> | null>> {
    return apiRequest(`/api/services/print?uuid=${uuid}`, {
        method: "GET",
        token,
        signal,
        guard: (data): data is Uint8Array<ArrayBuffer> =>
            data instanceof Uint8Array,
    });
}
