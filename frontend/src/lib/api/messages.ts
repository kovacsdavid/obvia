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

import type { ApiResult } from "@/lib/api/types";

const statusMessages: Record<number, string> = {
    400: "Bad request. Please check the data you entered!",
    401: "Your session has expired. Please log in again!",
    403: "You do not have permission to perform this action.",
    404: "The requested resource was not found.",
    408: "The server did not receive a response in time. Please try again!",
    409: "Conflict: the data was modified by someone else in the meantime.",
    413: "The submitted data is too large.",
    415: "Unsupported data format.",
    422: "Please correct the fields that were filled in incorrectly!",
    500: "Internal server error. Please try again later!",
    502: "The server is currently unavailable (502). Try again later!",
    503: "The service is temporarily unavailable. Try again later!",
    504: "The server did not respond in time (504). Try again later!",
};

export function getErrorMessage(
    result: Exclude<ApiResult<unknown, unknown>, { kind: "success" }>,
): string | null {
    switch (result.kind) {
        case "aborted":
            return null;
        case "timeout":
            return "The request timed out. Check your connection and try again!";
        case "network_error":
            return result.offline
                ? "No internet connection. Connect to a network and try again!"
                : "Could not connect to the server. Please try again!";
        case "rate_limited":
            return result.retryAfterSeconds !== undefined
                ? `Too many requests. Please wait ${result.retryAfterSeconds} seconds!`
                : "Too many requests. Please wait a moment and try again!";
        case "invalid_response":
            return "The server sent a response in an unexpected format.";
        case "http_error":
            return (
                result.body?.error.message ??
                statusMessages[result.status] ??
                (result.status >= 500
                    ? `Server error (${result.status}). Try again later!`
                    : `The request failed (${result.status}).`)
            );
    }
}
