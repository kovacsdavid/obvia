/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2025 Kovács Dávid <kapcsolat@kovacsdavid.dev>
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

import type { ReactNode } from "react";
import { Footer } from "./Footer";
import { AppSidebar } from "@/components/app-sidebar";
import {
    Breadcrumb,
    BreadcrumbItem,
    BreadcrumbLink,
    BreadcrumbList,
    BreadcrumbPage,
    BreadcrumbSeparator,
} from "@/components/ui/breadcrumb";
import { Separator } from "@/components/ui/separator";
import { SidebarInset, SidebarTrigger } from "@/components/ui/sidebar";
import { SidebarProvider } from "@/context/sidebar/SidebarProvider";
import { useLocation } from "react-router";

export function Layout({ children }: { children: ReactNode }) {
    const breadcrumbMap: Record<string, string> = {
        "/login": "Login",
        "/register": "Register",
        "/dashboard": "Dashboard",
        "/database/create": "Create database",
        "/database/edit": "Edit database",
        "/database/list": "Database list",
        "/database/details": "Database details",
        "/customer/create": "Create customer",
        "/customer/edit": "Edit customer",
        "/customer/list": "Customer list",
        "/customer/details": "Customer details",
        "/inventory/create": "Create inventory",
        "/inventory/edit": "Edit inventory",
        "/inventory/list": "Inventory list",
        "/inventory/details": "Inventory details",
        "/inventory-movement/create": "Create inventory movement",
        "/inventory-movement/edit": "Edit inventory movement",
        "/inventory-movement/list": "Inventory movement list",
        "/inventory-movement/details": "Inventory movement details",
        "/inventory-reservation/create": "Create inventory reservation",
        "/inventory-reservation/edit": "Edit inventory reservation",
        "/inventory-reservation/list": "Inventory reservation list",
        "/inventory-reservation/details": "Inventory reservation details",
        "/product/create": "Create product",
        "/product/edit": "Edit product",
        "/product/list": "Product list",
        "/product/details": "Product details",
        "/project/create": "Create project",
        "/project/edit": "Edit project",
        "/project/list": "Project list",
        "/project/details": "Project details",
        "/tag/create": "Create tag",
        "/tag/edit": "Edit tag",
        "/tag/list": "Tag list",
        "/tag/details": "Tag details",
        "/task/create": "Create task",
        "/task/edit": "Edit task",
        "/task/list": "Task list",
        "/task/details": "Task details",
        "/user/create": "Create user",
        "/user/edit": "Edit user",
        "/user/list": "User list",
        "/user/details": "User details",
        "/warehouse/create": "Create warehouse",
        "/warehouse/edit": "Edit warehouse",
        "/warehouse/list": "Warehouse list",
        "/warehouse/details": "Warehouse details",
        "/service/create": "Create service",
        "/service/edit": "Edit service",
        "/service/list": "Service list",
        "/service/details": "Service details",
        "/worksheet/create": "Create worksheet",
        "/worksheet/edit": "Edit worksheet",
        "/worksheet/list": "Worksheet list",
        "/worksheet/details": "Worksheet details",
        "/handover-acceptance/create": "Create handover and acceptance",
        "/handover-acceptance/edit": "Edit handover and acceptance",
        "/handover-acceptance/list": "Handover and acceptance list",
        "/handover-acceptance/details": "Handover and acceptance details",
        "/tax/create": "Create tax",
        "/tax/edit": "Edit tax",
        "/tax/list": "Tax list",
        "/tax/details": "Tax details",
        "/": "Home",
    };
    const { pathname } = useLocation();
    let currentTitle = "";
    const match = Object.keys(breadcrumbMap).filter((key) => {
        return pathname.includes(key);
    });
    if (match.length > 0) {
        currentTitle = breadcrumbMap[match[0]];
    }
    return (
        <SidebarProvider>
            <AppSidebar />
            <SidebarInset>
                <header className="flex h-16 shrink-0 items-center gap-2 border-b px-4">
                    <SidebarTrigger className="-ml-1" />
                    <Separator
                        orientation="vertical"
                        className="mr-2 data-[orientation=vertical]:h-4"
                    />
                    <Breadcrumb>
                        <BreadcrumbList>
                            <BreadcrumbItem className="hidden md:block">
                                <BreadcrumbLink href="#">obvia</BreadcrumbLink>
                            </BreadcrumbItem>
                            <BreadcrumbSeparator className="hidden md:block" />
                            <BreadcrumbItem>
                                <BreadcrumbPage>{currentTitle}</BreadcrumbPage>
                            </BreadcrumbItem>
                        </BreadcrumbList>
                    </Breadcrumb>
                </header>
                <div className="flex flex-1 flex-col gap-4 p-4">
                    <main className="flex-1 container mx-auto px-4 py-6">
                        {children}
                    </main>
                    <Footer />
                </div>
            </SidebarInset>
        </SidebarProvider>
    );
}
