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

import { configureStore } from "@reduxjs/toolkit";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RootState } from "@/store";
import type { ServiceUserInput } from "./interface";
import * as servicesApi from "./service";
import { notifyApiError } from "@/lib/api/notifyApiErrors";
import * as services from "./slice";

vi.mock("./service", () => ({
    create: vi.fn(),
    update: vi.fn(),
    list: vi.fn(),
    get: vi.fn(),
    get_full: vi.fn(),
    deleteItem: vi.fn(),
    select_list: vi.fn(),
    print: vi.fn(),
}));

vi.mock("@/lib/api/notifyApiErrors", () => ({ notifyApiError: vi.fn() }));

vi.mock("@/components/modules/auth/lib/slice.ts", async () => {
    const { createAsyncThunk } = await import("@reduxjs/toolkit");
    return {
        isLogoutInProgress: () => false,
        refreshAccessToken: createAsyncThunk(
            "auth/refreshAccessToken",
            async (_, { dispatch }) => {
                dispatch({ type: "test/refreshed" });
                return { kind: "success" as const };
            },
        ),
    };
});

const input: ServiceUserInput = {
    id: "service-1",
    name: "Installation",
    description: null,
    default_price: null,
    default_tax_id: null,
    currency_code: null,
    status: "active",
    unit_of_measure_id: "unit-1",
    new_unit_of_measure: "",
};

const result = { kind: "http_error", status: 500 } as const;

function makeStore() {
    const initialState = {
        auth: { login: { token: "old-token" } },
    } as RootState;
    return configureStore({
        reducer: (state = initialState, action) =>
            action.type === "test/refreshed"
                ? {
                      ...state,
                      auth: {
                          ...state.auth,
                          login: { ...state.auth.login, token: "fresh-token" },
                      },
                  }
                : state,
    });
}

type Dispatch = ReturnType<typeof makeStore>["dispatch"];

const cases = [
    {
        name: "create",
        api: servicesApi.create,
        argument: input,
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.create({ input, silent })),
    },
    {
        name: "update",
        api: servicesApi.update,
        argument: input,
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.update({ input, silent })),
    },
    {
        name: "list",
        api: servicesApi.list,
        argument: "page=2",
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.list({ query: "page=2", silent })),
    },
    {
        name: "get",
        api: servicesApi.get,
        argument: "service-1",
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.get({ uuid: "service-1", silent })),
    },
    {
        name: "get_full",
        api: servicesApi.get_full,
        argument: "service-1",
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.get_full({ uuid: "service-1", silent })),
    },
    {
        name: "deleteItem",
        api: servicesApi.deleteItem,
        argument: "service-1",
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.deleteItem({ uuid: "service-1", silent })),
    },
    {
        name: "select_list",
        api: servicesApi.select_list,
        argument: "currencies",
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.select_list({ list: "currencies", silent })),
    },
    {
        name: "print",
        api: servicesApi.print,
        argument: "service-1",
        run: (dispatch: Dispatch, silent?: boolean) =>
            dispatch(services.print({ uuid: "service-1", silent })),
    },
];

describe("service thunks", () => {
    beforeEach(() => {
        vi.clearAllMocks();
        for (const testCase of cases) {
            const apiMock = testCase.api as unknown as {
                mockResolvedValue(value: unknown): unknown;
            };
            apiMock.mockResolvedValue(result);
        }
    });

    it.each(cases)(
        "refreshes, forwards the token and signal, and notifies for $name",
        async ({ api, argument, run }) => {
            const store = makeStore();
            const action = await run(store.dispatch);
            expect(action.payload).toEqual(result);
            expect(api).toHaveBeenCalledOnce();
            expect(api).toHaveBeenCalledWith(
                argument,
                "fresh-token",
                expect.any(AbortSignal),
            );
            expect(notifyApiError).toHaveBeenCalledExactlyOnceWith(result);
        },
    );

    it.each(cases)(
        "suppresses notifications for silent $name",
        async ({ api, argument, run }) => {
            const store = makeStore();
            const action = await run(store.dispatch, true);
            expect(action.payload).toEqual(result);
            expect(api).toHaveBeenCalledOnce();
            expect(api).toHaveBeenCalledWith(
                argument,
                "fresh-token",
                expect.any(AbortSignal),
            );
            expect(notifyApiError).not.toHaveBeenCalled();
        },
    );
});
