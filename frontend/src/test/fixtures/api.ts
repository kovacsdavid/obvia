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

export const apiUser = {
    id: "user-1",
    email: "user@example.test",
    first_name: "Anna",
    last_name: null,
    status: "active",
    locale: "en-US",
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiCountry = { code: "HU", name: "Hungary" };
export const apiCurrency = { code: "EUR", number: "978", name: "Euro" };

export const apiAddressFull = {
    id: "address-1",
    type: "billing",
    country: apiCountry,
    postal_code: "1234",
    settlement: "Budapest",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiCustomerFull = {
    id: "customer-1",
    name: "Customer",
    status: "active",
    customer_type: "natural",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiUnitOfMeasure = {
    id: "unit-1",
    unit_of_measure: "box",
    created_by_id: apiUser.id,
    created_at: "2026-01-01",
};

export const apiProductFull = {
    id: "product-1",
    name: "Product",
    unit_of_measure: apiUnitOfMeasure,
    status: "active",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiWarehouseFull = {
    id: "warehouse-1",
    name: "Warehouse",
    status: "active",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiTaxFull = {
    id: "tax-1",
    description: "VAT",
    country: apiCountry,
    tax_category: "standard",
    is_rate_applicable: true,
    is_default: false,
    status: "active",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiInventoryFull = {
    id: "inventory-1",
    product: apiProductFull,
    warehouse: apiWarehouseFull,
    quantity_on_hand: "2",
    quantity_reserved: "1",
    quantity_available: "1",
    currency: apiCurrency,
    status: "active",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiServiceFull = {
    id: "service-1",
    name: "Service",
    status: "active",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
    unit_of_measure: apiUnitOfMeasure,
};

export const apiWorksheetFull = {
    id: "worksheet-1",
    display_id: "WS-1",
    customer: apiCustomerFull,
    created_by: apiUser,
    status: "open",
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
    net_material_cost: "0",
    gross_material_cost: "0",
    net_work_cost: "10",
    gross_work_cost: "12",
};

export const apiTaskFull = {
    id: "task-1",
    worksheet: apiWorksheetFull,
    service: apiServiceFull,
    currency: apiCurrency,
    tax: apiTaxFull,
    created_by: apiUser,
    status: "open",
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};

export const apiInventoryMovementFull = {
    id: "movement-1",
    inventory: apiInventoryFull,
    movement_type: "out",
    quantity: "2",
    tax: apiTaxFull,
    movement_date: "2026-01-01",
    created_by: apiUser,
    created_at: "2026-01-01",
};

export const apiInventoryReservationFull = {
    id: "reservation-1",
    inventory: apiInventoryFull,
    quantity: "3",
    status: "active",
    created_by: apiUser,
    created_at: "2026-01-01",
    updated_at: "2026-01-01",
};
