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

import * as React from "react";

import { UserData } from "@/components/user-data.tsx";
import {
    Sidebar,
    SidebarContent,
    SidebarGroup,
    SidebarGroupContent,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarRail,
} from "@/components/ui/sidebar";
import { useSidebar } from "@/hooks/use_sidebar";
import { useAuth } from "@/hooks/use_auth";
import { logoutAndRevokeRefreshToken } from "@/components/modules/auth/lib/slice.ts";
import { useAppDispatch } from "@/store/hooks.ts";
import { Link, useLocation } from "react-router";
import { Button } from "@/components/ui";
import {
    Boxes,
    Database,
    HandCoins,
    HandPlatter,
    KeyRound,
    ListTodo,
    LogOut,
    MapPinHouse,
    NotebookPen,
    NotebookText,
    Package,
    UsersRound,
    Warehouse,
    UserRoundCog,
    House,
} from "lucide-react";
import { ThemeToggle } from "@/components/theme-toggle";

interface NavigationItem {
    title: string;
    url?: string;
    click?: () => void;
    publicOnly?: boolean;
    private?: boolean;
    needActiveDatabase: boolean;
    icon?: React.ReactNode;
    isActive: boolean;
}

interface NavigationSection {
    title: string;
    url: string;
    items: NavigationItem[];
}

interface NavigationData {
    navMain: NavigationSection[];
}

export function AppSidebar({ ...props }: React.ComponentProps<typeof Sidebar>) {
    const dispatch = useAppDispatch();
    const location = useLocation();
    const { isLoggedIn, hasActiveDatabase } = useAuth();
    const handleLogout = () => {
        dispatch(logoutAndRevokeRefreshToken());
    };
    const { toggleSidebar, setOpen, isMobile } = useSidebar();

    const mobileCloseOnClick = () => {
        if (isMobile) {
            toggleSidebar();
        }
    };
    const data: NavigationData = {
        navMain: [
            {
                title: "Dashboard",
                url: "#",
                items: [
                    {
                        title: "Dashboard",
                        url: "/dashboard",
                        private: true,
                        needActiveDatabase: false,
                        icon: <MapPinHouse />,
                        isActive: location.pathname.includes("/dashboard"),
                    },
                ],
            },
            {
                title: "Database",
                url: "#",
                items: [
                    {
                        title: "Database",
                        url: "/database/list",
                        private: true,
                        needActiveDatabase: false,
                        icon: <Database />,
                        isActive: location.pathname.includes("/database/list"),
                    },
                ],
            },
            {
                title: "Master data",
                url: "#",
                items: [
                    // {
                    //   title: "Users",
                    //   url: "/user/list",
                    //   private: true,
                    //   icon: <UserCog/>,
                    //   isActive: location.pathname.includes("/database/list"),
                    // },
                    {
                        title: "Customers",
                        url: "/customer/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <UsersRound />,
                        isActive: location.pathname.includes("/customer/list"),
                    },
                    //{
                    //  title: "Tags",
                    //  url: "/tag/list",
                    //  private: true,
                    //  needActiveDatabase: true,
                    //  icon: <Tag/>,
                    //  isActive: location.pathname.includes("/tag/list"),
                    //},
                    {
                        title: "Warehouses",
                        url: "/warehouse/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <Warehouse />,
                        isActive: location.pathname.includes("/warehouse/list"),
                    },
                    {
                        title: "Taxes",
                        url: "/tax/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <HandCoins />,
                        isActive: location.pathname.includes("/tax/list"),
                    },
                ],
            },
            {
                title: "Stock",
                url: "#",
                items: [
                    {
                        title: "Products",
                        url: "/product/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <Package />,
                        isActive: location.pathname.includes("/product/list"),
                    },
                    {
                        title: "Inventory",
                        url: "/inventory/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <Boxes />,
                        isActive: location.pathname.includes("/inventory/list"),
                    },
                ],
            },
            {
                title: "Workflow",
                url: "#",
                items: [
                    {
                        title: "Services",
                        url: "/service/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <HandPlatter />,
                        isActive: location.pathname.includes("/service/list"),
                    },
                    {
                        title: "Tasks",
                        url: "/task/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <ListTodo />,
                        isActive: location.pathname.includes("/task/list"),
                    },
                    //          {
                    //            title: "Projektek",
                    //            url: "/project/list",
                    //            private: true,
                    //            needActiveDatabase: true,
                    //            icon: <FolderOpen />,
                    //            isActive: location.pathname.includes("/project/list"),
                    //          },
                    {
                        title: "Worksheets",
                        url: "/worksheet/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <NotebookText />,
                        isActive: location.pathname.includes("/worksheet/list"),
                    },
                    {
                        title: "Handover and acceptance",
                        url: "/handover-acceptance/list",
                        private: true,
                        needActiveDatabase: true,
                        icon: <NotebookPen />,
                        isActive: location.pathname.includes(
                            "/handover-acceptance/list",
                        ),
                    },
                ],
            },

            {
                title: "Home",
                url: "#",
                items: [
                    {
                        title: "Home",
                        url: "/",
                        publicOnly: true,
                        needActiveDatabase: false,
                        icon: <House />,
                        isActive: location.pathname === "/",
                    },
                ],
            },
            {
                title: "My account",
                url: "#",
                items: [
                    {
                        title: "Login",
                        url: "/login",
                        publicOnly: true,
                        needActiveDatabase: false,
                        icon: <KeyRound />,
                        isActive: location.pathname.includes("/login"),
                    },
                    {
                        title: "Register",
                        url: "/register",
                        icon: <NotebookPen />,
                        publicOnly: true,
                        needActiveDatabase: false,
                        isActive: location.pathname.includes("/register"),
                    },
                    {
                        title: "Settings",
                        url: "/user/settings",
                        icon: <UserRoundCog />,
                        private: true,
                        needActiveDatabase: false,
                        isActive: location.pathname.includes("/user/settings"),
                    },
                    {
                        title: "Logout",
                        click: handleLogout,
                        icon: <LogOut />,
                        private: true,
                        needActiveDatabase: false,
                        isActive: false,
                    },
                ],
            },
        ],
    };
    return (
        <Sidebar
            onMouseEnter={() => setOpen(true)}
            onMouseLeave={() => setOpen(false)}
            collapsible={isMobile ? "offcanvas" : "icon"}
            {...props}
        >
            <SidebarHeader>{isLoggedIn ? <UserData /> : null}</SidebarHeader>
            <SidebarContent className="pb-10">
                {data.navMain.map((item) => {
                    const filteredItems = item.items.filter(
                        (item) =>
                            !(
                                (item.private && !isLoggedIn) ||
                                (item.publicOnly && isLoggedIn)
                            ) &&
                            (!item.needActiveDatabase ||
                                (item.needActiveDatabase && hasActiveDatabase)),
                    );
                    return filteredItems.length === 0 ? null : (
                        <SidebarGroup key={item.title}>
                            <SidebarGroupLabel>{item.title}</SidebarGroupLabel>
                            <SidebarGroupContent>
                                <SidebarMenu>
                                    {filteredItems.map((item) => (
                                        <SidebarMenuItem key={item.title}>
                                            <SidebarMenuButton
                                                asChild
                                                isActive={item.isActive}
                                            >
                                                {item.url ? (
                                                    <Link
                                                        onClick={
                                                            mobileCloseOnClick
                                                        }
                                                        to={item.url}
                                                        key={item.title}
                                                    >
                                                        {item.icon
                                                            ? item.icon
                                                            : ""}
                                                        {item.title}
                                                    </Link>
                                                ) : typeof item.click ===
                                                  "function" ? (
                                                    <Button
                                                        key={item.title}
                                                        onClick={() => {
                                                            mobileCloseOnClick();
                                                            if (
                                                                typeof item.click ===
                                                                "function"
                                                            ) {
                                                                item.click();
                                                            }
                                                        }}
                                                        asChild
                                                        variant={"ghost"}
                                                    >
                                                        <div className="justify-start cursor-pointer">
                                                            {item.icon
                                                                ? item.icon
                                                                : ""}
                                                            {item.title}
                                                        </div>
                                                    </Button>
                                                ) : (
                                                    <span key={item.title}>
                                                        {item.title}
                                                    </span>
                                                )}
                                            </SidebarMenuButton>
                                        </SidebarMenuItem>
                                    ))}
                                </SidebarMenu>
                            </SidebarGroupContent>
                        </SidebarGroup>
                    );
                })}
                <SidebarGroup className="mb-3">
                    <SidebarGroupLabel>Theme</SidebarGroupLabel>
                    <SidebarGroupContent>
                        <ThemeToggle />
                    </SidebarGroupContent>
                </SidebarGroup>
            </SidebarContent>
            <SidebarRail />
        </Sidebar>
    );
}
