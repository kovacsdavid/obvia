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

import type { z } from "zod";
import type {
    createTaskResponseSchema,
    deleteTaskResponseSchema,
    paginatedTaskFullListResponseSchema,
    taskErrorsSchema,
    taskFullListSchema,
    taskFullResponseSchema,
    taskFullSchema,
    taskResponseSchema,
    taskSchema,
    taskUserInputSchema,
    updateTaskResponseSchema,
} from "./schemas";

export type TaskUserInput = z.infer<typeof taskUserInputSchema>;
export type Task = z.infer<typeof taskSchema>;
export type TaskErrors = z.infer<typeof taskErrorsSchema>;
export type TaskFull = z.infer<typeof taskFullSchema>;
export type TaskFullList = z.infer<typeof taskFullListSchema>;
export type CreateTaskResponse = z.infer<typeof createTaskResponseSchema>;
export type UpdateTaskResponse = z.infer<typeof updateTaskResponseSchema>;
export type DeleteTaskResponse = z.infer<typeof deleteTaskResponseSchema>;
export type TaskResponse = z.infer<typeof taskResponseSchema>;
export type TaskFullResponse = z.infer<typeof taskFullResponseSchema>;
export type PaginatedTaskFullListResponse = z.infer<
    typeof paginatedTaskFullListResponseSchema
>;
