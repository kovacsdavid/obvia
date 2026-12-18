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

import { cleanup, render, screen } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { configureStore } from "@reduxjs/toolkit";
import { Provider } from "react-redux";
import { MemoryRouter } from "react-router";
import { afterEach, describe, expect, it, vi } from "vitest";
import authReducer, { loginUser } from "@/components/modules/auth/lib/slice";
import App from "./App";

vi.mock("@/components/layout/Layout", () => ({
    Layout: ({ children }: { children: React.ReactNode }) => <>{children}</>,
}));
vi.mock("@/components/ui/toast", () => ({ Toaster: () => null }));

const page = (name: string) => ({ default: () => <div>{name} page</div> });

vi.mock("@/components/modules/landing_page/LandingPage", () => page("Landing"));
vi.mock("@/components/modules/auth/Login", () => page("Login"));
vi.mock("@/components/modules/auth/Register", () => page("Register"));
vi.mock("@/components/modules/auth/ForgottenPassword", () =>
    page("ForgottenPassword"),
);
vi.mock("@/components/modules/auth/EmailVerification", () =>
    page("EmailVerification"),
);
vi.mock("@/components/modules/dashboard/Dashboard", () => page("Dashboard"));
vi.mock("@/components/modules/settings/Settings", () => page("Settings"));
vi.mock("@/components/modules/customers/Edit", () => page("CustomerEdit"));
vi.mock("@/components/modules/customers/List", () => page("CustomerList"));
vi.mock("@/components/modules/customers/View", () => page("CustomerView"));
vi.mock("@/components/modules/handover_and_acceptance/List", () =>
    page("HandoverList"),
);
vi.mock("@/components/modules/inventory_movements/Edit", () =>
    page("MovementEdit"),
);
vi.mock("@/components/modules/inventory_movements/List", () =>
    page("MovementList"),
);

// Remaining lazy modules are never visited in these tests; stub them so
// importing App stays cheap.
for (const m of [
    "inventory",
    "inventory_reservations",
    "products",
    "tasks",
    "warehouses",
    "worksheets",
    "databases",
    "taxes",
    "services",
]) {
    for (const v of ["Edit", "List", "View"]) {
        vi.doMock(`@/components/modules/${m}/${v}`, () => page(`${m}${v}`));
    }
}

function renderAt(path: string, loggedIn: boolean) {
    const store = configureStore({ reducer: { auth: authReducer } });
    if (loggedIn) {
        store.dispatch(
            loginUser({
                user: { id: "1", email: "a@b.c" },
                claims: { sub: "1" },
                token: "t",
            } as never),
        );
    }
    return render(
        <Provider store={store}>
            <MemoryRouter initialEntries={[path]}>
                <App />
            </MemoryRouter>
        </Provider>,
    );
}

afterEach(cleanup);

describe("App routes", () => {
    it.each([
        ["/", "Landing page"],
        ["/login", "Login page"],
        ["/register", "Register page"],
        ["/verify-email/abc-123", "EmailVerification page"],
        ["/forgotten-password", "ForgottenPassword page"],
        ["/forgotten-password/abc-123", "ForgottenPassword page"],
    ])("renders public route %s without logging in", async (path, text) => {
        renderAt(path, false);
        expect(await screen.findByText(text)).toBeInTheDocument();
    });

    it.each([
        ["/dashboard", "Dashboard page"],
        ["/user/settings", "Settings page"],
        ["/customer/create", "CustomerEdit page"],
        ["/customer/edit/42", "CustomerEdit page"],
        ["/customer/list", "CustomerList page"],
        ["/customer/details/42", "CustomerView page"],
        ["/handover-acceptance/list", "HandoverList page"],
        ["/inventory-movement/list/7", "MovementList page"],
        ["/inventory-movement/create/7", "MovementEdit page"],
    ])("renders private route %s when logged in", async (path, text) => {
        renderAt(path, true);
        expect(await screen.findByText(text)).toBeInTheDocument();
    });

    it.each(["/dashboard", "/customer/list", "/user/settings"])(
        "redirects %s to the login page when logged out",
        async (path) => {
            renderAt(path, false);
            expect(await screen.findByText("Login page")).toBeInTheDocument();
        },
    );

    it.each([
        "/bejelentkezes",
        "/regisztracio",
        "/vezerlopult",
        "/email_megerosites/abc-123",
        "/elfelejtett_jelszo/abc-123",
        "/vevo/lista",
        "/felhasznalo/beallitasok",
        "/atadas-atvetel/lista",
    ])("no longer serves the old Hungarian path %s", (path) => {
        const { container } = renderAt(path, true);
        expect(container).toBeEmptyDOMElement();
    });
});
