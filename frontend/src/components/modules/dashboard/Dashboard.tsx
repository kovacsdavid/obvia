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

import { Button } from "@/components/ui";
import { useAuth } from "@/hooks/use_auth";
import {
    Boxes,
    Database,
    HandCoins,
    HandPlatter,
    NotebookPen,
    NotebookText,
    Package,
    UsersRound,
    Warehouse,
} from "lucide-react";
import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
} from "@/components/ui/card.tsx";
import { useNavigate } from "react-router";

export default function Dashboard() {
    const { hasActiveDatabase } = useAuth();

    const navigate = useNavigate();
    return (
        <>
            <Card className="mb-5 max-w-3xl mx-auto">
                <CardHeader>
                    <CardTitle>Munkafolyamat</CardTitle>
                </CardHeader>
                <CardContent>
                    <Button
                        onClick={() => navigate("/atadas-atvetel/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <NotebookPen /> Átadás-átvétel
                    </Button>
                    <Button
                        onClick={() => navigate("/munkalap/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <NotebookText /> Munkalapok
                    </Button>
                </CardContent>
            </Card>
            <Card className="mb-5 max-w-3xl mx-auto">
                <CardHeader>
                    <CardTitle>Készlet</CardTitle>
                </CardHeader>
                <CardContent>
                    <Button
                        onClick={() => navigate("/raktarkeszlet/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <Boxes /> Raktárkészlet
                    </Button>
                </CardContent>
            </Card>
            <Card className="mb-5 max-w-3xl mx-auto">
                <CardHeader>
                    <CardTitle>Törzsadatok</CardTitle>
                </CardHeader>
                <CardContent>
                    <Button
                        onClick={() => navigate("/vevo/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <UsersRound /> Vevők
                    </Button>
                    <Button
                        onClick={() => navigate("/termek/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <Package /> Termékek
                    </Button>
                    <Button
                        onClick={() => navigate("/szolgaltatas/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <HandPlatter /> Szolgáltatások
                    </Button>
                    <Button
                        onClick={() => navigate("/raktar/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <Warehouse /> Raktárak
                    </Button>
                    <Button
                        onClick={() => navigate("/ado/lista")}
                        disabled={!hasActiveDatabase}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <HandCoins /> Adók
                    </Button>
                </CardContent>
            </Card>
            <Card className="max-w-3xl mx-auto">
                <CardHeader>
                    <CardTitle>Adatbázis</CardTitle>
                </CardHeader>
                <CardContent>
                    <Button
                        onClick={() => navigate("/adatbazis/lista")}
                        variant={"outline"}
                        className="p-8 mb-5 w-full"
                    >
                        <Database /> Adatbázis
                    </Button>
                </CardContent>
            </Card>
        </>
    );
}
