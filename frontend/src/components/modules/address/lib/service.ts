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

import {
    isSelectOptionListResponse,
    type SelectOptionListResponse,
} from "@/lib/interface";
import { apiRequest } from "@/lib/api/request";
import type { ApiResult } from "@/lib/api/types";

export async function select_list(
    list: string,
    token: string | null,
    signal?: AbortSignal,
    param?: string,
): Promise<ApiResult<SelectOptionListResponse>> {
    const query = new URLSearchParams({ list });
    if (param !== undefined) query.set("param", param);
    return apiRequest(`/api/address/select_list?${query.toString()}`, {
        method: "GET",
        token,
        signal,
        guard: isSelectOptionListResponse,
    });
}
