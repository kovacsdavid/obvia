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
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach, expect, it, vi } from "vitest";
import type { ReactNode } from "react";
import View from "./View";
import { apiUser } from "@/test/fixtures/api";

const mocks = vi.hoisted(() => ({ dispatch: vi.fn(), navigate: vi.fn() }));
vi.mock("react-router", () => ({
    Link: ({ to, children }: { to: string; children: ReactNode }) => (
        <a href={to}>{children}</a>
    ),
    useNavigate: () => mocks.navigate,
    useParams: () => ({ id: "warehouse-id" }),
}));
vi.mock("@/store/hooks.ts", () => ({ useAppDispatch: () => mocks.dispatch }));
vi.mock("@/hooks/use_auth", () => ({ useAuth: () => ({ claims: null }) }));
vi.mock("@/components/modules/activity_feed/ActivityFeed", () => ({
    default: () => null,
}));
vi.mock("@/components/modules/warehouses/lib/slice.ts", () => ({
    get_full: (payload: unknown) => ({ kind: "get_full", payload }),
    deleteItem: (payload: unknown) => ({ kind: "delete", payload }),
}));
afterEach(cleanup);

it("loads the full warehouse and renders it", async () => {
    mocks.dispatch.mockReturnValue({
        unwrap: async () => ({
            kind: "success",
            data: {
                data: {
                    id: "warehouse-id",
                    name: "Main warehouse",
                    contact_name: "Alice",
                    contact_phone: null,
                    status: "active",
                    created_by: apiUser,
                    created_at: "2026-01-01T00:00:00Z",
                    updated_at: "2026-01-01T00:00:00Z",
                    deleted_at: null,
                },
            },
        }),
    });
    render(<View />);
    expect(await screen.findByText("Main warehouse")).toBeInTheDocument();
    expect(screen.getByText("Alice")).toBeInTheDocument();
    expect(mocks.dispatch).toHaveBeenCalledWith({
        kind: "get_full",
        payload: { uuid: "warehouse-id" },
    });
});

it("only deletes the warehouse after confirmation", async () => {
    mocks.dispatch.mockClear();
    mocks.navigate.mockClear();
    mocks.dispatch.mockImplementation((action: { kind: string }) => ({
        unwrap: async () =>
            action.kind === "get_full"
                ? {
                      kind: "success",
                      data: {
                          data: {
                              id: "warehouse-id",
                              name: "Main warehouse",
                              status: "active",
                              created_by: apiUser,
                              created_at: "2026-01-01T00:00:00Z",
                              updated_at: "2026-01-01T00:00:00Z",
                          },
                      },
                  }
                : { kind: "success", data: {} },
    }));
    render(<View />);
    await screen.findByText("Main warehouse");
    fireEvent.click(screen.getByRole("button", { name: "Törlés" }));
    expect(mocks.dispatch).not.toHaveBeenCalledWith({
        kind: "delete",
        payload: { uuid: "warehouse-id" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Mégsem" }));
    expect(mocks.navigate).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Törlés" }));
    fireEvent.click(screen.getByRole("button", { name: "Törlés" }));
    expect(mocks.dispatch).toHaveBeenCalledWith({
        kind: "delete",
        payload: { uuid: "warehouse-id" },
    });
    await waitFor(() => expect(mocks.navigate).toHaveBeenCalledWith(-1));
});
