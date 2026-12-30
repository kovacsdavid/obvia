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

import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach, expect, it, vi } from "vitest";
import { ActionTooltip } from "./action-tooltip";
import { Button } from "./button";

afterEach(cleanup);

it("labels a button, shows its tooltip on focus, and preserves its action", async () => {
    const onClick = vi.fn();
    render(
        <ActionTooltip label="Nyomtatás">
            <Button onClick={onClick}>Print icon</Button>
        </ActionTooltip>,
    );

    const button = screen.getByRole("button", { name: "Nyomtatás" });
    fireEvent.focus(button);
    expect(await screen.findByText("Nyomtatás")).toBeVisible();
    fireEvent.click(button);
    expect(onClick).toHaveBeenCalledOnce();
});

it("renders a labeled link without nesting a button", async () => {
    render(
        <ActionTooltip label="Módosítás">
            <Button asChild>
                <a href="/edit">Edit icon</a>
            </Button>
        </ActionTooltip>,
    );

    const link = screen.getByRole("link", { name: "Módosítás" });
    expect(link).toHaveAttribute("href", "/edit");
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
    fireEvent.focus(link);
    expect(await screen.findByText("Módosítás")).toBeVisible();
});

it("shows the tooltip on pointer hover", async () => {
    render(
        <ActionTooltip label="Törlés">
            <Button>Delete icon</Button>
        </ActionTooltip>,
    );

    const button = screen.getByRole("button", { name: "Törlés" });
    fireEvent.pointerEnter(button, { pointerType: "mouse" });
    fireEvent.mouseOver(button);
    fireEvent.mouseEnter(button);
    expect(await screen.findByText("Törlés")).toBeVisible();
});
