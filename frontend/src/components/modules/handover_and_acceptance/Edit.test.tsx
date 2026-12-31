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
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Edit from "./Edit";

const mocks = vi.hoisted(() => ({
    id: undefined as string | undefined,
    timezone: "Europe/Budapest" as string | undefined,
    dispatch: vi.fn(),
}));

vi.mock("react-router", () => ({
    useNavigate: () => vi.fn(),
    useParams: () => ({ id: mocks.id }),
}));
vi.mock("@/hooks/use_auth", () => ({
    useAuth: () => ({ claims: { tz: mocks.timezone } }),
}));
vi.mock("@/store/hooks.ts", () => ({ useAppDispatch: () => mocks.dispatch }));
vi.mock("@/components/modules/handover_and_acceptance/lib/slice.ts", () => ({
    select_list: (payload: unknown) => ({ kind: "list", payload }),
    get_full: (payload: unknown) => ({ kind: "get", payload }),
    create: (payload: unknown) => ({ kind: "create", payload }),
    update: (payload: unknown) => ({ kind: "update", payload }),
}));
vi.mock("@/components/modules/customers/Edit.tsx", () => ({
    default: ({
        createOnly,
        onSuccess,
        onCancel,
    }: {
        createOnly?: boolean;
        onSuccess: (customer: { id: string }) => void;
        onCancel: () => void;
    }) => (
        <div>
            <span>
                {createOnly ? "Customer create-only" : "Customer route mode"}
            </span>
            <button
                type="button"
                onClick={() => onSuccess({ id: "new-customer" })}
            >
                Complete customer
            </button>
            <button type="button" onClick={onCancel}>
                Cancel customer
            </button>
        </div>
    ),
}));
vi.mock("@/components/ui/toast-lib", () => ({ toast: { add: vi.fn() } }));

describe("receipt date and time form", () => {
    beforeEach(() => {
        mocks.id = undefined;
        mocks.timezone = "Europe/Budapest";
        mocks.dispatch.mockReset();
        mocks.dispatch.mockImplementation(
            (action: { kind: string; payload?: { list?: string } }) => ({
                unwrap: async () => ({
                    kind: "success",
                    data: {
                        data:
                            action.kind === "get"
                                ? {
                                      customer: { id: "customer" },
                                      item_identifier_type: {
                                          id: "identifier",
                                      },
                                      item_identifier_value: "serial",
                                      received_at:
                                          "2026-10-25T01:30:12.123456Z",
                                  }
                                : action.kind === "list"
                                  ? action.payload?.list === "customers"
                                      ? [
                                            {
                                                value: "customer-1",
                                                title: "Northwind Repair",
                                            },
                                            {
                                                value: "customer-2",
                                                title: "Southwind Repair",
                                            },
                                        ]
                                      : []
                                  : action.kind === "create" ||
                                      action.kind === "update"
                                    ? { id: "handover-id" }
                                    : null,
                    },
                }),
            }),
        );
    });
    afterEach(() => {
        cleanup();
        vi.useRealTimers();
    });

    it("filters customers and submits the selected customer ID", async () => {
        render(<Edit />);
        const customer = screen.getByRole("combobox", { name: "Vevő" });
        fireEvent.keyDown(customer, { key: "ArrowDown" });
        fireEvent.change(customer, { target: { value: "Northwind" } });
        fireEvent.click(
            await screen.findByRole("option", { name: "Northwind Repair" }),
        );

        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "create",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            customer_id: "customer-1",
                        }),
                    }),
                }),
            ),
        );
    });

    it("defaults to now in the account timezone and submits that instant untouched", async () => {
        vi.useFakeTimers({ toFake: ["Date"] });
        vi.setSystemTime(new Date("2026-07-02T10:30:45.123Z"));
        render(<Edit />);
        const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
        await waitFor(() => expect(field).toHaveValue("2026-07-02T12:30"));

        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "create",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            received_at: "2026-07-02T10:30:45.123Z",
                        }),
                    }),
                }),
            ),
        );
    });

    it.each([undefined, "invalid/timezone"])(
        "keeps the mount instant when timezone %s becomes valid and changes",
        async (timezone) => {
            vi.useFakeTimers({ toFake: ["Date"] });
            vi.setSystemTime(new Date("2026-07-02T10:30:45.123Z"));
            mocks.timezone = timezone;
            const { rerender } = render(<Edit />);
            const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
            expect(field).toHaveValue("");

            vi.setSystemTime(new Date("2026-07-02T11:30:45.123Z"));
            mocks.timezone = "Europe/Budapest";
            rerender(<Edit />);
            expect(field).toHaveValue("2026-07-02T12:30");

            mocks.timezone = "America/New_York";
            rerender(<Edit />);
            expect(field).toHaveValue("2026-07-02T06:30");
            fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
            await waitFor(() =>
                expect(mocks.dispatch).toHaveBeenCalledWith(
                    expect.objectContaining({
                        kind: "create",
                        payload: expect.objectContaining({
                            input: expect.objectContaining({
                                received_at: "2026-07-02T10:30:45.123Z",
                            }),
                        }),
                    }),
                ),
            );
        },
    );

    it("keeps an entered receipt time when the timezone changes", async () => {
        const { rerender } = render(<Edit />);
        const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
        fireEvent.change(field, { target: { value: "2026-07-02T12:30" } });
        mocks.timezone = "America/New_York";
        rerender(<Edit />);
        expect(field).toHaveValue("2026-07-02T12:30");
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "create",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            received_at: "2026-07-02T16:30:00.000Z",
                        }),
                    }),
                }),
            ),
        );
    });

    it("does not show a default while the existing record is loading", async () => {
        mocks.id = "existing";
        mocks.dispatch.mockImplementation((action: { kind: string }) => ({
            unwrap: () =>
                action.kind === "get"
                    ? new Promise(() => {})
                    : Promise.resolve({ kind: "success", data: { data: [] } }),
        }));
        render(<Edit />);
        const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({ kind: "get" }),
            ),
        );
        expect(field).toHaveValue("");
    });

    it("submits the exact default instant during a repeated hour", async () => {
        vi.useFakeTimers({ toFake: ["Date"] });
        vi.setSystemTime(new Date("2026-10-25T00:30:45.123Z"));
        render(<Edit />);
        const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
        await waitFor(() => expect(field).toHaveValue("2026-10-25T02:30"));
        expect(screen.queryByText("Időeltolás")).not.toBeInTheDocument();

        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "create",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            received_at: "2026-10-25T00:30:45.123Z",
                        }),
                    }),
                }),
            ),
        );
    });

    it("sends a new local time as UTC", async () => {
        render(<Edit />);
        fireEvent.change(screen.getByLabelText(/Átvétel dátuma és időpontja/), {
            target: { value: "2026-07-02T12:30" },
        });
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "create",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            received_at: "2026-07-02T10:30:00.000Z",
                        }),
                    }),
                }),
            ),
        );
    });

    it("preserves an untouched timestamp in the repeated hour including fractional seconds", async () => {
        mocks.id = "existing";
        render(<Edit />);
        const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
        await waitFor(() => expect(field).toHaveValue("2026-10-25T02:30"));
        fireEvent.click(screen.getByRole("button", { name: "Módosítás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "update",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            received_at: "2026-10-25T01:30:12.123456Z",
                        }),
                    }),
                }),
            ),
        );
    });

    it("blocks nonexistent times and repeated times without an offset choice", async () => {
        render(<Edit />);
        const field = screen.getByLabelText(/Átvétel dátuma és időpontja/);
        fireEvent.change(field, { target: { value: "2026-03-29T02:30" } });
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        expect(
            screen.getByText(/óraátállítás miatt nem létezik/),
        ).toBeInTheDocument();
        fireEvent.change(field, { target: { value: "2026-10-25T02:30" } });
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        expect(
            screen.getByText(/Válassza ki az időeltolást/),
        ).toBeInTheDocument();
        expect(mocks.dispatch).not.toHaveBeenCalledWith(
            expect.objectContaining({ kind: "create" }),
        );
    });

    it("requires a valid account timezone", () => {
        mocks.timezone = undefined;
        render(<Edit />);
        fireEvent.change(screen.getByLabelText(/Átvétel dátuma és időpontja/), {
            target: { value: "2026-07-02T12:30" },
        });
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        expect(
            screen.getByText(/időzóna nincs megadva vagy érvénytelen/),
        ).toBeInTheDocument();
        expect(mocks.dispatch).not.toHaveBeenCalledWith(
            expect.objectContaining({ kind: "create" }),
        );
    });

    it("submits the chosen offset for a repeated hour", async () => {
        render(<Edit />);
        fireEvent.change(screen.getByLabelText(/Átvétel dátuma és időpontja/), {
            target: { value: "2026-10-25T02:30" },
        });
        fireEvent.keyDown(
            screen.getByRole("combobox", { name: "Időeltolás" }),
            { key: "ArrowDown" },
        );
        fireEvent.click(
            await screen.findByRole("option", { name: "UTC+01:00" }),
        );
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "create",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            received_at: "2026-10-25T01:30:00.000Z",
                        }),
                    }),
                }),
            ),
        );
    });

    it("creates a customer in an edit dialog and selects it on the handover", async () => {
        mocks.id = "handover-id";
        render(<Edit />);
        await waitFor(() =>
            expect(screen.getByLabelText("Azonosító értéke")).toHaveValue(
                "serial",
            ),
        );
        fireEvent.change(screen.getByLabelText("Azonosító értéke"), {
            target: { value: "kept" },
        });
        fireEvent.click(screen.getAllByRole("button")[0]);
        expect(screen.getByText("Customer create-only")).toBeInTheDocument();
        fireEvent.click(
            screen.getByRole("button", { name: "Complete customer" }),
        );
        await waitFor(() =>
            expect(
                screen.queryByText("Customer create-only"),
            ).not.toBeInTheDocument(),
        );
        expect(
            mocks.dispatch.mock.calls.filter(
                ([action]) =>
                    action.kind === "list" &&
                    action.payload.list === "customers",
            ),
        ).toHaveLength(2);
        expect(screen.getByLabelText("Azonosító értéke")).toHaveValue("kept");
        fireEvent.click(screen.getByRole("button", { name: "Módosítás" }));
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith(
                expect.objectContaining({
                    kind: "update",
                    payload: expect.objectContaining({
                        input: expect.objectContaining({
                            customer_id: "new-customer",
                        }),
                    }),
                }),
            ),
        );
    });

    it("closes the customer dialog without changing the handover", async () => {
        mocks.id = "handover-id";
        render(<Edit />);
        await waitFor(() =>
            expect(screen.getByLabelText("Azonosító értéke")).toHaveValue(
                "serial",
            ),
        );
        fireEvent.change(screen.getByLabelText("Azonosító értéke"), {
            target: { value: "kept" },
        });
        fireEvent.click(screen.getAllByRole("button")[0]);
        fireEvent.click(
            screen.getByRole("button", { name: "Cancel customer" }),
        );
        await waitFor(() =>
            expect(
                screen.queryByText("Customer create-only"),
            ).not.toBeInTheDocument(),
        );
        expect(screen.getByLabelText("Azonosító értéke")).toHaveValue("kept");
    });

    it.each([false, true])(
        "keeps indexed accessory errors aligned in edit mode %s",
        async (editing) => {
            mocks.id = editing ? "existing" : undefined;
            const originalDispatch = mocks.dispatch.getMockImplementation()!;
            mocks.dispatch.mockImplementation((action: { kind: string }) =>
                action.kind === "create" || action.kind === "update"
                    ? {
                          unwrap: async () => ({
                              kind: "http_error",
                              status: 422,
                              body: {
                                  error: {
                                      message: "Validation error",
                                      fields: {
                                          item_identifier_value:
                                              "Identifier error",
                                          included_accessories: [
                                              null,
                                              "Second accessory error",
                                              "Third accessory error",
                                          ],
                                      },
                                  },
                              },
                          }),
                      }
                    : originalDispatch(action),
            );
            render(<Edit />);
            if (editing) {
                await waitFor(() =>
                    expect(
                        screen.getByLabelText("Azonosító értéke"),
                    ).toHaveValue("serial"),
                );
            }
            const add = screen.getByRole("button", {
                name: "Tartozék hozzáadása",
            });
            fireEvent.click(add);
            fireEvent.click(add);
            fireEvent.click(add);
            fireEvent.change(screen.getByLabelText("Tartozék 1"), {
                target: { value: "Valid accessory" },
            });
            fireEvent.click(
                screen.getByRole("button", {
                    name: editing ? "Módosítás" : "Létrehozás",
                }),
            );

            expect(
                await screen.findByText("Second accessory error"),
            ).toBeInTheDocument();
            expect(screen.getByLabelText("Tartozék 1")).not.toHaveAttribute(
                "aria-describedby",
            );
            expect(
                screen.getByLabelText("Tartozék 2"),
            ).toHaveAccessibleDescription("Second accessory error");
            expect(
                screen.getByLabelText("Tartozék 3"),
            ).toHaveAccessibleDescription("Third accessory error");
            expect(screen.getByLabelText("Tartozék 2")).toHaveAttribute(
                "aria-invalid",
                "true",
            );

            fireEvent.change(screen.getByLabelText("Tartozék 2"), {
                target: { value: "Fixed" },
            });
            expect(
                screen.queryByText("Second accessory error"),
            ).not.toBeInTheDocument();
            expect(
                screen.getByLabelText("Tartozék 3"),
            ).toHaveAccessibleDescription("Third accessory error");
            expect(screen.getByText("Identifier error")).toBeInTheDocument();

            fireEvent.click(
                screen.getByRole("button", { name: "Tartozék 1 törlése" }),
            );
            expect(
                screen.getByLabelText("Tartozék 2"),
            ).toHaveAccessibleDescription("Third accessory error");
            fireEvent.click(add);
            expect(screen.getByLabelText("Tartozék 3")).not.toHaveAttribute(
                "aria-describedby",
            );
            expect(
                screen.getByLabelText("Tartozék 2"),
            ).toHaveAccessibleDescription("Third accessory error");
            fireEvent.click(
                screen.getByRole("button", { name: "Tartozék 2 törlése" }),
            );
            expect(
                screen.queryByText("Third accessory error"),
            ).not.toBeInTheDocument();
            expect(screen.getByText("Identifier error")).toBeInTheDocument();
        },
    );

    it("keeps accessory controls locked until a pending save finishes", async () => {
        let resolveSave!: (value: unknown) => void;
        const save = new Promise((resolve) => {
            resolveSave = resolve;
        });
        const originalDispatch = mocks.dispatch.getMockImplementation()!;
        mocks.dispatch.mockImplementation((action: { kind: string }) =>
            action.kind === "create"
                ? { unwrap: () => save }
                : originalDispatch(action),
        );
        render(<Edit />);
        const add = screen.getByRole("button", { name: "Tartozék hozzáadása" });
        fireEvent.click(add);
        const input = screen.getByLabelText("Tartozék 1");
        const remove = screen.getByRole("button", {
            name: "Tartozék 1 törlése",
        });
        const submit = screen.getByRole("button", { name: "Létrehozás" });
        fireEvent.click(submit);
        expect(add).toBeDisabled();
        expect(input).toBeDisabled();
        expect(remove).toBeDisabled();
        expect(submit).toBeDisabled();
        fireEvent.submit(submit.closest("form")!);
        expect(
            mocks.dispatch.mock.calls.filter(
                ([action]) => action.kind === "create",
            ),
        ).toHaveLength(1);

        await act(async () => {
            resolveSave({ kind: "network_error", offline: false });
            await save;
        });
        expect(add).toBeEnabled();
        expect(input).toBeEnabled();
        expect(remove).toBeEnabled();
        expect(submit).toBeEnabled();
    });
});
