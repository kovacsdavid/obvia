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
        "/bejelentkezes": "Login",
        "/regisztracio": "Register",
        "/vezerlopult": "Dashboard",
        "/adatbazis/letrehozas": "Create database",
        "/adatbazis/modositas": "Edit database",
        "/adatbazis/lista": "Database list",
        "/adatbazis/reszletek": "Database details",
        "/vevo/letrehozas": "Create customer",
        "/vevo/modositas": "Edit customer",
        "/vevo/lista": "Customer list",
        "/vevo/reszletek": "Customer details",
        "/raktarkeszlet/letrehozas": "Create inventory",
        "/raktarkeszlet/modositas": "Edit inventory",
        "/raktarkeszlet/lista": "Inventory list",
        "/raktarkeszlet/reszletek": "Inventory details",
        "/raktarkeszlet-mozgas/letrehozas": "Create inventory movement",
        "/raktarkeszlet-mozgas/modositas": "Edit inventory movement",
        "/raktarkeszlet-mozgas/lista": "Inventory movement list",
        "/raktarkeszlet-mozgas/reszletek": "Inventory movement details",
        "/raktarkeszlet-foglalas/letrehozas": "Create inventory reservation",
        "/raktarkeszlet-foglalas/modositas": "Edit inventory reservation",
        "/raktarkeszlet-foglalas/lista": "Inventory reservation list",
        "/raktarkeszlet-foglalas/reszletek": "Inventory reservation details",
        "/termek/letrehozas": "Create product",
        "/termek/modositas": "Edit product",
        "/termek/lista": "Product list",
        "/termek/reszletek": "Product details",
        "/projekt/letrehozas": "Create project",
        "/projekt/modositas": "Edit project",
        "/projekt/lista": "Project list",
        "/projekt/reszletek": "Project details",
        "/cimke/letrehozas": "Create tag",
        "/cimke/modositas": "Edit tag",
        "/cimke/lista": "Tag list",
        "/cimke/reszletek": "Tag details",
        "/feladat/letrehozas": "Create task",
        "/feladat/modositas": "Edit task",
        "/feladat/lista": "Task list",
        "/feladat/reszletek": "Task details",
        "/felhasznalo/letrehozas": "Create user",
        "/felhasznalo/modositas": "Edit user",
        "/felhasznalo/lista": "User list",
        "/felhasznalo/reszletek": "User details",
        "/raktar/letrehozas": "Create warehouse",
        "/raktar/modositas": "Edit warehouse",
        "/raktar/lista": "Warehouse list",
        "/raktar/reszletek": "Warehouse details",
        "/szolgaltatas/letrehozas": "Create service",
        "/szolgaltatas/modositas": "Edit service",
        "/szolgaltatas/lista": "Service list",
        "/szolgaltatas/reszletek": "Service details",
        "/munkalap/letrehozas": "Create worksheet",
        "/munkalap/modositas": "Edit worksheet",
        "/munkalap/lista": "Worksheet list",
        "/munkalap/reszletek": "Worksheet details",
        "/atadas-atvetel/letrehozas": "Create handover and acceptance",
        "/atadas-atvetel/modositas": "Edit handover and acceptance",
        "/atadas-atvetel/lista": "Handover and acceptance list",
        "/atadas-atvetel/reszletek": "Handover and acceptance details",
        "/ado/letrehozas": "Create tax",
        "/ado/modositas": "Edit tax",
        "/ado/lista": "Tax list",
        "/ado/reszletek": "Tax details",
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
