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

import { Badge } from "@/components/ui/badge";

interface TaxCategoryProps {
    taxCategory: string;
}

const TAX_CATEGORY_LABELS: Record<string, string> = {
    AK: "Standard tax rate",
    AAM: "Subjective tax exempt",
    TAM: "Objective tax exempt",
    KBAET: "Tax-exempt intra-Community supply of goods",
    KBAUK: "Intra-Community sale of a new means of transport",
    EAM: "Tax-exempt export of goods (to a third country)",
    NAM: "Tax exemption related to international transactions",
    ATK: "Outside the scope of VAT",
    EUFAD37: "Service performed in another member state (Section 37 (1))",
    EUFADE: "Other reverse-charge transaction performed in another member state",
    EUE: "Non-reverse-charge transaction performed in another member state",
    HO: "Transaction performed in a third country",
    REFUNDABLE_VAT: "VAT reimbursed by the beneficiary",
    NONREFUNDABLE_VAT: "VAT not reimbursed by the beneficiary",
};

export default function TaxCategory({ taxCategory }: TaxCategoryProps) {
    const label = TAX_CATEGORY_LABELS[taxCategory];

    if (!label) {
        return <Badge variant="destructive">Unknown tax category</Badge>;
    }

    return (
        <Badge
            title={label}
            className="bg-blue-50 text-blue-700 dark:bg-blue-950 dark:text-blue-300"
        >
            {taxCategory}
        </Badge>
    );
}
