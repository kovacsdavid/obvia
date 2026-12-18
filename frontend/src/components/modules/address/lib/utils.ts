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

import type {
    Address,
    AddressFull,
} from "@/components/modules/address/lib/interface";

export function normalizeAddress(
    address: Address | AddressFull | null | undefined,
): Address | null {
    if (address == null) return null;

    let formAddress: Address;
    if (
        "country" in address &&
        typeof address.country === "object" &&
        address.country !== null &&
        "code" in address.country
    ) {
        const fullAddress = address as AddressFull;
        formAddress = {
            id: fullAddress.id,
            type: fullAddress.type,
            country_code: fullAddress.country.code,
            postal_code: fullAddress.postal_code,
            settlement: fullAddress.settlement,
            mailbox: fullAddress.mailbox ?? null,
            topographic_number: fullAddress.topographic_number ?? null,
            name_of_public_space: fullAddress.name_of_public_space ?? null,
            type_of_public_space: fullAddress.type_of_public_space ?? null,
            house_number: fullAddress.house_number ?? null,
            building: fullAddress.building ?? null,
            stairway: fullAddress.stairway ?? null,
            floor: fullAddress.floor ?? null,
            door: fullAddress.door ?? null,
        };
    } else {
        formAddress = address as Address;
    }

    return {
        ...formAddress,
        mailbox: formAddress.mailbox ?? "",
        topographic_number: formAddress.topographic_number ?? "",
        name_of_public_space: formAddress.name_of_public_space ?? "",
        type_of_public_space: formAddress.type_of_public_space ?? "",
        house_number: formAddress.house_number ?? "",
        building: formAddress.building ?? "",
        stairway: formAddress.stairway ?? "",
        floor: formAddress.floor ?? "",
        door: formAddress.door ?? "",
    };
}

export const defaultAddress = () => ({
    id: "",
    type: "full_address",
    country_code: "HU",
    postal_code: "",
    settlement: "",
    mailbox: "",
    topographic_number: "",
    name_of_public_space: "",
    type_of_public_space: "",
    house_number: "",
    building: "",
    stairway: "",
    floor: "",
    door: "",
});
