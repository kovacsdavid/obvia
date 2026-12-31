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

import { useState } from "react";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PhoneInput } from "./phone-input";

afterEach(cleanup);

function ControlledPhoneInput({
    initialValue = "",
    defaultCountryCode,
}: {
    initialValue?: string;
    defaultCountryCode?: string;
}) {
    const [value, setValue] = useState(initialValue);
    return (
        <>
            <label htmlFor="phone">Telefonszám</label>
            <PhoneInput
                id="phone"
                value={value}
                onChange={setValue}
                defaultCountryCode={defaultCountryCode}
            />
            <output>{value}</output>
        </>
    );
}

describe("PhoneInput", () => {
    it("joins separate fields and displays the matching flag", () => {
        render(<ControlledPhoneInput />);
        fireEvent.change(screen.getByLabelText("Országhívószám"), {
            target: { value: "36" },
        });
        fireEvent.change(screen.getByLabelText("Telefonszám"), {
            target: { value: "301234567" },
        });
        expect(screen.getByLabelText("Országhívószám")).toHaveValue("+36");
        expect(screen.getByRole("img", { name: "Magyarország" })).toBeVisible();
        expect(screen.getByText("+36301234567")).toBeInTheDocument();
    });

    it("splits existing international numbers and preserves unknown values", () => {
        const onChange = vi.fn();
        const { rerender } = render(
            <PhoneInput id="phone" value="+36301234567" onChange={onChange} />,
        );
        expect(screen.getByLabelText("Országhívószám")).toHaveValue("+36");
        expect(screen.getByPlaceholderText("301234567")).toHaveValue(
            "301234567",
        );
        rerender(<PhoneInput id="phone" value="123" onChange={onChange} />);
        expect(screen.getByLabelText("Országhívószám")).toHaveValue("");
        expect(screen.getByPlaceholderText("301234567")).toHaveValue("123");
        expect(onChange).not.toHaveBeenCalled();
    });

    it("does not guess a flag for an ambiguous calling code", () => {
        render(<ControlledPhoneInput />);
        fireEvent.change(screen.getByLabelText("Országhívószám"), {
            target: { value: "+1" },
        });
        expect(screen.queryByRole("img")).not.toBeInTheDocument();
    });

    it("does not infer a flag from an incomplete calling code", () => {
        render(<ControlledPhoneInput />);
        fireEvent.change(screen.getByLabelText("Telefonszám"), {
            target: { value: "312345678" },
        });
        fireEvent.change(screen.getByLabelText("Országhívószám"), {
            target: { value: "+3" },
        });
        expect(screen.queryByRole("img")).not.toBeInTheDocument();
    });

    it("clears the optional value when both fields are cleared", () => {
        render(<ControlledPhoneInput initialValue="+36301234567" />);
        fireEvent.change(screen.getByLabelText("Országhívószám"), {
            target: { value: "" },
        });
        fireEvent.change(screen.getByLabelText("Telefonszám"), {
            target: { value: "" },
        });
        expect(screen.getByRole("status")).toHaveTextContent("");
        expect(screen.queryByRole("img")).not.toBeInTheDocument();
    });

    it("keeps the default code visible when the optional number is cleared", () => {
        render(<ControlledPhoneInput defaultCountryCode="+36" />);
        fireEvent.change(screen.getByLabelText("Telefonszám"), {
            target: { value: "301234567" },
        });
        expect(screen.getByRole("status")).toHaveTextContent("+36301234567");
        fireEvent.change(screen.getByLabelText("Telefonszám"), {
            target: { value: "" },
        });
        expect(screen.getByRole("status")).toBeEmptyDOMElement();
        expect(screen.getByLabelText("Országhívószám")).toHaveValue("+36");
    });
});
