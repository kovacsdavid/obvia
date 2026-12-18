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
    Boxes,
    ClipboardList,
    Database,
    HandCoins,
    MessageSquareText,
    Package,
    Printer,
    ShieldCheck,
    UsersRound,
    Warehouse,
    type LucideIcon,
} from "lucide-react";

export type LandingFeatureStatus = "available" | "beta" | "coming_soon";

export interface LandingFeature {
    id: string;
    title: string;
    description: string;
    icon: LucideIcon;
    status?: LandingFeatureStatus;
}

export const FEATURE_STATUS_LABELS: Record<LandingFeatureStatus, string> = {
    available: "Available",
    beta: "Beta",
    coming_soon: "Coming soon",
};

export const LANDING_FEATURES: readonly LandingFeature[] = [
    {
        id: "multi-tenant",
        title: "Multiple organizations, separate databases",
        description:
            "Each organization gets its own isolated database, so data stays securely separated.",
        icon: Database,
    },
    {
        id: "auth",
        title: "Secure authentication",
        description:
            "Registration with email confirmation, forgotten password recovery and two-factor authentication (OTP).",
        icon: ShieldCheck,
    },
    {
        id: "customers",
        title: "Customers",
        description:
            "Customers and their contact details in one place, quickly searchable.",
        icon: UsersRound,
    },
    {
        id: "products-services",
        title: "Products and services",
        description: "Manage your products and services in one place.",
        icon: Package,
    },
    {
        id: "inventory",
        title: "Warehouses and inventory management",
        description:
            "Track multiple warehouses, stock levels, inventory movements and reservations.",
        icon: Warehouse,
    },
    {
        id: "taxes",
        title: "Taxes",
        description:
            "Manage tax rates and tax categories per country, with a default tax setting.",
        icon: HandCoins,
    },
    {
        id: "tasks-worksheets",
        title: "Tasks and worksheets",
        description:
            "Worksheets with tasks and their related material movements.",
        icon: ClipboardList,
    },
    {
        id: "comments-activity",
        title: "Comments and activity log",
        description:
            "Add comments to records, and look up changes in the activity log.",
        icon: MessageSquareText,
    },
    {
        id: "pdf-print",
        title: "PDF printing",
        description:
            "Records can be exported to a printable PDF with one click.",
        icon: Printer,
    },
    {
        id: "modular",
        title: "Continuously growing modules",
        description: "New modules keep arriving in the system.",
        icon: Boxes,
        status: "coming_soon",
    },
];
