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
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import Edit from "./Edit";

const mocks = vi.hoisted(() => ({
    id: undefined as string | undefined,
    dispatch: vi.fn(),
    navigate: vi.fn(),
}));

vi.mock("react-router", () => ({
    useNavigate: () => mocks.navigate,
    useParams: () => ({ id: mocks.id }),
}));
vi.mock("@/store/hooks.ts", () => ({ useAppDispatch: () => mocks.dispatch }));
vi.mock("@/components/modules/customers/lib/slice.ts", () => ({
    get_full: (payload: unknown) => ({ kind: "get", payload }),
    create: (payload: unknown) => ({ kind: "create", payload }),
    update: (payload: unknown) => ({ kind: "update", payload }),
}));
vi.mock("@/components/modules/address/Address", () => ({
    default: ({ label, value }: { label: string; value: unknown }) =>
        value == null ? null : <div>{label}</div>,
}));
vi.mock("@/components/ui/toast-lib", () => ({ toast: { add: vi.fn() } }));

const customer = {
    id: "customer-id",
    name: "Customer",
    contact_name: null,
    email: null,
    phone_number: null,
    status: "active",
    customer_type: "natural",
    billing_address: null,
    mailing_address: null,
};
const existingBillingAddress = {
    id: "address-id",
    type: "full_address",
    country: { code: "HU", name: "Magyarország" },
    postal_code: "1234",
    settlement: "Budapest",
};

describe("customer editor mode", () => {
    beforeEach(() => {
        mocks.id = undefined;
        mocks.dispatch.mockReset();
        mocks.navigate.mockReset();
        mocks.dispatch.mockImplementation(() => ({
            unwrap: async () => ({ kind: "success", data: { data: customer } }),
        }));
    });
    afterEach(cleanup);

    it("creates independently of the enclosing route and calls success", async () => {
        mocks.id = "handover-id";
        const onSuccess = vi.fn();
        render(<Edit createOnly onSuccess={onSuccess} />);

        expect(screen.getByText("Vevő létrehozás")).toBeInTheDocument();
        expect(screen.getByLabelText("Országhívószám")).toHaveValue("+36");
        expect(mocks.dispatch).not.toHaveBeenCalled();
        fireEvent.change(screen.getByLabelText("Név"), {
            target: { value: "New customer" },
        });
        fireEvent.change(screen.getByLabelText("Telefonszám"), {
            target: { value: "301234567" },
        });
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));

        await waitFor(() => expect(onSuccess).toHaveBeenCalledWith(customer));
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "create",
            payload: {
                input: expect.objectContaining({
                    id: null,
                    name: "New customer",
                    phone_number: "+36301234567",
                }),
            },
        });
        expect(mocks.dispatch).not.toHaveBeenCalledWith(
            expect.objectContaining({ kind: "get" }),
        );
        expect(mocks.dispatch).not.toHaveBeenCalledWith(
            expect.objectContaining({ kind: "update" }),
        );
        expect(mocks.navigate).not.toHaveBeenCalled();
    });

    it("calls cancel without navigating in create-only mode", () => {
        mocks.id = "worksheet-id";
        const onCancel = vi.fn();
        render(<Edit createOnly onCancel={onCancel} />);

        fireEvent.click(screen.getByRole("button", { name: "Mégse" }));
        expect(onCancel).toHaveBeenCalledOnce();
        expect(mocks.navigate).not.toHaveBeenCalled();
    });

    it("continues to fetch and update a standalone customer", async () => {
        mocks.id = "customer-id";
        render(<Edit />);

        await waitFor(() =>
            expect(screen.getByLabelText("Név")).toHaveValue("Customer"),
        );
        expect(screen.getByLabelText("Országhívószám")).toHaveValue("");
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "get",
            payload: { uuid: "customer-id" },
        });
        fireEvent.click(screen.getByRole("button", { name: "Módosítás" }));
        await waitFor(() =>
            expect(mocks.navigate).toHaveBeenCalledWith(
                "/vevo/reszletek/customer-id",
            ),
        );
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "update",
            payload: {
                input: expect.objectContaining({
                    id: "customer-id",
                    billing_address: null,
                }),
            },
        });
    });

    it("continues to create on the standalone creation route", async () => {
        render(<Edit />);
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));

        await waitFor(() =>
            expect(mocks.navigate).toHaveBeenCalledWith(
                "/vevo/reszletek/customer-id",
            ),
        );
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "create",
            payload: {
                input: expect.objectContaining({
                    id: null,
                    billing_address: undefined,
                    phone_number: "",
                }),
            },
        });
    });

    it("only includes a billing address when enabled", async () => {
        render(<Edit />);
        const checkbox = screen.getByRole("checkbox", {
            name: "Számlázási cím megadása",
        });
        expect(checkbox).not.toBeChecked();
        expect(screen.queryByText("Számlázási cím")).not.toBeInTheDocument();

        fireEvent.click(checkbox);
        expect(checkbox).toBeChecked();
        expect(screen.getByText("Számlázási cím")).toBeInTheDocument();
        fireEvent.click(screen.getByRole("button", { name: "Létrehozás" }));

        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith({
                kind: "create",
                payload: {
                    input: expect.objectContaining({
                        billing_address: expect.objectContaining({
                            id: "",
                            country_code: "HU",
                        }),
                    }),
                },
            }),
        );
    });

    it("preserves an existing billing address when toggled off and back on", async () => {
        mocks.id = "customer-id";
        mocks.dispatch.mockImplementation(() => ({
            unwrap: async () => ({
                kind: "success",
                data: {
                    data: {
                        ...customer,
                        billing_address: existingBillingAddress,
                    },
                },
            }),
        }));
        render(<Edit />);
        const checkbox = screen.getByRole("checkbox", {
            name: "Számlázási cím megadása",
        });
        await waitFor(() => expect(checkbox).toBeChecked());
        fireEvent.click(checkbox);
        expect(screen.queryByText("Számlázási cím")).not.toBeInTheDocument();
        fireEvent.click(checkbox);
        fireEvent.click(screen.getByRole("button", { name: "Módosítás" }));

        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith({
                kind: "update",
                payload: {
                    input: expect.objectContaining({
                        billing_address: expect.objectContaining({
                            id: "address-id",
                            postal_code: "1234",
                        }),
                    }),
                },
            }),
        );
    });

    it("removes an existing billing address when disabled", async () => {
        mocks.id = "customer-id";
        mocks.dispatch.mockImplementation(() => ({
            unwrap: async () => ({
                kind: "success",
                data: {
                    data: {
                        ...customer,
                        billing_address: existingBillingAddress,
                    },
                },
            }),
        }));
        render(<Edit />);
        const checkbox = screen.getByRole("checkbox", {
            name: "Számlázási cím megadása",
        });
        await waitFor(() => expect(checkbox).toBeChecked());
        fireEvent.click(checkbox);
        fireEvent.click(screen.getByRole("button", { name: "Módosítás" }));

        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith({
                kind: "update",
                payload: {
                    input: expect.objectContaining({
                        billing_address: undefined,
                    }),
                },
            }),
        );
    });

    it("loads an existing international phone number", async () => {
        mocks.id = "customer-id";
        mocks.dispatch.mockImplementation(() => ({
            unwrap: async () => ({
                kind: "success",
                data: { data: { ...customer, phone_number: "+43123456789" } },
            }),
        }));
        render(<Edit />);
        await waitFor(() =>
            expect(screen.getByLabelText("Országhívószám")).toHaveValue("+43"),
        );
        expect(screen.getByLabelText("Telefonszám")).toHaveValue("123456789");
    });
});
