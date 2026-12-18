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
    createWorksheetResponseSchema,
    deleteWorksheetResponseSchema,
    paginatedWorksheetFullListResponseSchema,
    updateWorksheetResponseSchema,
    worksheetErrorSchema,
    worksheetFullListSchema,
    worksheetFullResponseSchema,
    worksheetFullSchema,
    worksheetResponseSchema,
    worksheetSchema,
} from "./schemas";

export const isCreateWorksheetResponse = schemaGuard(
    createWorksheetResponseSchema,
);
export const isUpdateWorksheetResponse = schemaGuard(
    updateWorksheetResponseSchema,
);
export const isDeleteWorksheetResponse = schemaGuard(
    deleteWorksheetResponseSchema,
);
export const isWorksheet = schemaGuard(worksheetSchema);
export const isWorksheetError = schemaGuard(worksheetErrorSchema);
export const isWorksheetFull = schemaGuard(worksheetFullSchema);
export const isWorksheetFullList = schemaGuard(worksheetFullListSchema);
export const isWorksheetResponse = schemaGuard(worksheetResponseSchema);
export const isWorksheetFullResponse = schemaGuard(worksheetFullResponseSchema);
export const isPaginatedWorksheetFullListResponse = schemaGuard(
    paginatedWorksheetFullListResponseSchema,
);
