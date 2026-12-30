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
import {
    AsYouType,
    getCountries,
    getCountryCallingCode,
    parsePhoneNumberFromString,
    type CountryCode,
} from "libphonenumber-js";
import { Input } from "@/components/ui/input";

const countriesByCallingCode = new Map<string, CountryCode[]>();
for (const country of getCountries()) {
    const callingCode = getCountryCallingCode(country);
    const countries = countriesByCallingCode.get(callingCode) ?? [];
    countries.push(country);
    countriesByCallingCode.set(callingCode, countries);
}

const countryNames = new Intl.DisplayNames(["hu"], { type: "region" });

function splitPhoneNumber(value: string) {
    const parser = new AsYouType();
    parser.input(value);
    const callingCode = value.startsWith("+")
        ? parser.getCallingCode()
        : undefined;
    const countryCode = callingCode ? `+${callingCode}` : "";
    return {
        countryCode,
        number: value.slice(countryCode.length),
        lastValue: value,
    };
}

function countryFlag(country: CountryCode) {
    return String.fromCodePoint(
        ...[...country].map((character) => 127397 + character.charCodeAt(0)),
    );
}

interface PhoneInputProps {
    id: string;
    value: string;
    onChange: (value: string) => void;
    invalid?: boolean;
    defaultCountryCode?: string;
}

export function PhoneInput({
    id,
    value,
    onChange,
    invalid,
    defaultCountryCode,
}: PhoneInputProps) {
    const [parts, setParts] = useState(() => ({
        ...splitPhoneNumber(value),
        ...(!value && defaultCountryCode
            ? { countryCode: defaultCountryCode }
            : {}),
    }));
    if (parts.lastValue !== value) {
        setParts(splitPhoneNumber(value));
    }

    const countries = countriesByCallingCode.get(parts.countryCode.slice(1));
    const parsedCountry = parsePhoneNumberFromString(
        parts.countryCode + parts.number,
    )?.country;
    const country =
        countries?.length === 1
            ? countries[0]
            : parsedCountry && countries?.includes(parsedCountry)
              ? parsedCountry
              : undefined;

    function updateParts(countryCode: string, number: string) {
        const nextValue =
            !number && countryCode === defaultCountryCode
                ? ""
                : countryCode + number;
        setParts({ countryCode, number, lastValue: nextValue });
        onChange(nextValue);
    }

    return (
        <div className="flex min-w-0 gap-2">
            <div className="relative w-28 shrink-0">
                <Input
                    aria-label="Országhívószám"
                    aria-invalid={invalid}
                    type="tel"
                    autoComplete="tel-country-code"
                    placeholder="+36"
                    value={parts.countryCode}
                    onChange={(event) => {
                        const nextCode = event.target.value;
                        updateParts(
                            nextCode && !nextCode.startsWith("+")
                                ? `+${nextCode}`
                                : nextCode,
                            parts.number,
                        );
                    }}
                    className={country ? "pr-10" : undefined}
                />
                {country && (
                    <span
                        role="img"
                        aria-label={countryNames.of(country)}
                        className="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2"
                    >
                        {countryFlag(country)}
                    </span>
                )}
            </div>
            <Input
                id={id}
                aria-invalid={invalid}
                type="tel"
                autoComplete="tel-national"
                placeholder="301234567"
                value={parts.number}
                onChange={(event) =>
                    updateParts(parts.countryCode, event.target.value)
                }
            />
        </div>
    );
}
