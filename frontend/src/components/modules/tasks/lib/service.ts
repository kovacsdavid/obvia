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
    type CreateTaskResponse,
    type DeleteTaskResponse,
    type PaginatedTaskFullListResponse,
    type TaskErrors,
    type TaskFullResponse,
    type TaskResponse,
    type TaskUserInput,
    type UpdateTaskResponse,
} from "@/components/modules/tasks/lib/interface.ts";
import {
    isSelectOptionListResponse,
    type SelectOptionListResponse,
} from "@/lib/interface.ts";
import {
    isCreateTaskResponse,
    isDeleteTaskResponse,
    isPaginatedTaskFullListResponse,
    isTaskErrors,
    isTaskFullResponse,
    isTaskResponse,
    isUpdateTaskResponse,
} from "@/components/modules/tasks/lib/guards.ts";
import { apiRequest } from "@/lib/api/request";
import type { ApiResult } from "@/lib/api/types";

export async function create(
    input: TaskUserInput,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<CreateTaskResponse, TaskErrors>> {
    return apiRequest(`/api/tasks/create`, {
        method: "POST",
        token,
        signal,
        guard: isCreateTaskResponse,
        formErrorGuard: isTaskErrors,
        body: input,
    });
}

export async function list(
    worksheetId: string | undefined,
    query: string | null,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<PaginatedTaskFullListResponse>> {
    const uri = () => {
        const withQuery = query !== null;
        const withWorksheetId = typeof worksheetId !== "undefined";
        if (withQuery && withWorksheetId) {
            return `/api/tasks/list?worksheet_id=${worksheetId ?? ""}&q=${query}`;
        } else if (withQuery) {
            return `/api/tasks/list?q=${query}`;
        } else if (withWorksheetId) {
            return `/api/tasks/list?worksheet_id=${worksheetId ?? ""}`;
        } else {
            return "/api/tasks/list";
        }
    };
    return apiRequest(uri(), {
        method: "GET",
        token,
        signal,
        guard: isPaginatedTaskFullListResponse,
    });
}

export async function select_list(
    list: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<SelectOptionListResponse>> {
    return apiRequest(`/api/tasks/select_list?list=${list}`, {
        method: "GET",
        token,
        signal,
        guard: isSelectOptionListResponse,
    });
}

export async function get_full(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<TaskFullResponse>> {
    return apiRequest(`/api/tasks/get_full?uuid=${uuid}`, {
        method: "GET",
        token,
        signal,
        guard: isTaskFullResponse,
    });
}

export async function update(
    input: TaskUserInput,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<UpdateTaskResponse, TaskErrors>> {
    return apiRequest(`/api/tasks/update`, {
        method: "PUT",
        token,
        signal,
        guard: isUpdateTaskResponse,
        formErrorGuard: isTaskErrors,
        body: input,
    });
}

export async function get(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<TaskResponse>> {
    return apiRequest(`/api/tasks/get?uuid=${uuid}`, {
        method: "GET",
        token,
        signal,
        guard: isTaskResponse,
    });
}

export async function deleteItem(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<DeleteTaskResponse>> {
    return apiRequest(`/api/tasks/delete?uuid=${uuid}`, {
        method: "DELETE",
        token,
        signal,
        guard: isDeleteTaskResponse,
    });
}

export async function print(
    uuid: string,
    token: string | null,
    signal?: AbortSignal,
): Promise<ApiResult<Uint8Array<ArrayBuffer> | null>> {
    return apiRequest(`/api/tasks/print?uuid=${uuid}`, {
        method: "GET",
        token,
        signal,
        guard: (data): data is Uint8Array<ArrayBuffer> =>
            data instanceof Uint8Array,
    });
}
