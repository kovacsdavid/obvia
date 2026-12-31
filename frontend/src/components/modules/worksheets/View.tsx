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

import { NavLink, Link, useParams } from "react-router";
import React, { useEffect } from "react";
import { useAppDispatch } from "@/store/hooks.ts";
import { get_full } from "@/components/modules/worksheets/lib/slice.ts";
import {
    Table,
    TableBody,
    TableCell,
    TableRow,
} from "@/components/ui/table.tsx";
import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
} from "@/components/ui/card.tsx";
import { Button } from "@/components/ui";
import {
    formatDateLocal,
    formatNumber,
    openPopup,
    updateWindowWithPdfData,
} from "@/lib/utils.ts";
import type { WorksheetFull } from "@/components/modules/worksheets/lib/interface.ts";
import { useNavigate } from "react-router";
import { Pencil, Printer, Trash } from "lucide-react";
import { Link as LinkIcon } from "lucide-react";
import ActivityFeed from "@/components/modules/activity_feed/ActivityFeed";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import { ButtonGroup } from "@/components/ui/button-group";
import { ActionTooltip } from "@/components/ui/action-tooltip";
import { DeleteConfirmation } from "@/components/ui/delete-confirmation";
import { handleApiResult } from "@/lib/api/handleApiResult";
import Status from "@/components/modules/worksheets/Status";
import {
    print,
    deleteItem,
} from "@/components/modules/worksheets/lib/slice.ts";
import TaskList from "@/components/modules/tasks/List";
import InventoryMovementsList from "@/components/modules/inventory_movements/List";

export default function View() {
    const [data, setData] = React.useState<WorksheetFull | null>(null);
    const dispatch = useAppDispatch();
    const params = useParams();
    const navigate = useNavigate();
    const { claims } = useAuth();

    useEffect(() => {
        if (typeof params["id"] === "string") {
            dispatch(get_full({ uuid: params["id"] }))
                .unwrap()
                .then((result) => {
                    handleApiResult(result, {
                        onSuccess: ({ data }) => {
                            if (typeof data !== "undefined") {
                                setData(data);
                            }
                        },
                    });
                });
        }
    }, [dispatch, params]);

    const handlePrint = async (id: string) => {
        const handler = openPopup();

        if (!handler) {
            return;
        }

        dispatch(print({ uuid: id }))
            .unwrap()
            .then((result) => {
                handleApiResult(result, {
                    onSuccess: (data) => {
                        if (data !== null) {
                            updateWindowWithPdfData(handler, data);
                        } else {
                            handler.close();
                            return;
                        }
                    },
                    onError: () => {
                        handler.close();
                        return;
                    },
                });
            })
            .catch(() => {
                handler.close();
                return;
            });
    };

    const handleDelete = async (id: string) => {
        const result = await dispatch(deleteItem({ uuid: id })).unwrap();

        handleApiResult(result, {
            onSuccess: () => {
                navigate("/munkalap/lista");
            },
        });
    };

    return (
        <>
            {data !== null ? (
                <>
                    <Card>
                        <CardHeader>
                            <CardTitle>Munkalap</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <ButtonGroup className="mb-8 ml-auto">
                                <ActionTooltip label="Módosítás">
                                    <Button
                                        variant={"secondary"}
                                        asChild
                                        size={"sm"}
                                    >
                                        <Link
                                            to={`/munkalap/modositas/${data.id}`}
                                        >
                                            <Pencil />
                                        </Link>
                                    </Button>
                                </ActionTooltip>
                                <ActionTooltip label="Nyomtatás">
                                    <Button
                                        size={"sm"}
                                        variant={"secondary"}
                                        onClick={() => handlePrint(data.id)}
                                    >
                                        <Printer />
                                    </Button>
                                </ActionTooltip>
                                <DeleteConfirmation
                                    onConfirm={() => handleDelete(data.id)}
                                >
                                    {(requestDelete) => (
                                        <ActionTooltip label="Törlés">
                                            <Button
                                                size={"sm"}
                                                variant={"destructive"}
                                                onClick={requestDelete}
                                            >
                                                <Trash />
                                            </Button>
                                        </ActionTooltip>
                                    )}
                                </DeleteConfirmation>
                            </ButtonGroup>
                            <Table>
                                <TableBody>
                                    <TableRow>
                                        <TableCell>Azonosító</TableCell>
                                        <TableCell>{data.display_id}</TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Leírás</TableCell>
                                        <TableCell>
                                            {data.description ?? ""}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Vevő</TableCell>
                                        <TableCell>
                                            <NavLink
                                                to={`/vevo/reszletek/${data.customer.id}`}
                                            >
                                                {data.customer.name}{" "}
                                                <LinkIcon
                                                    size={15}
                                                    className="inline"
                                                />
                                            </NavLink>
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Nettó anyagköltség
                                        </TableCell>
                                        <TableCell>
                                            {formatNumber(
                                                data.net_material_cost,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Bruttó anyagköltség
                                        </TableCell>
                                        <TableCell>
                                            {formatNumber(
                                                data.gross_material_cost,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Nettó munkadíj</TableCell>
                                        <TableCell>
                                            {formatNumber(data.net_work_cost)}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Bruttó munkadíj</TableCell>
                                        <TableCell>
                                            {formatNumber(data.gross_work_cost)}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Státusz</TableCell>
                                        <TableCell>
                                            <Status status={data.status} />
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Létrehozta</TableCell>
                                        <TableCell>
                                            {getUserDisplayName(
                                                data.created_by,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Létrehozva</TableCell>
                                        <TableCell>
                                            {formatDateLocal(
                                                data.created_at,
                                                claims?.loc,
                                                claims?.tz,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Frissítve</TableCell>
                                        <TableCell>
                                            {formatDateLocal(
                                                data.updated_at,
                                                claims?.loc,
                                                claims?.tz,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                </TableBody>
                            </Table>
                            <div className="mt-8 text-right">
                                <Button
                                    className="mr-3"
                                    type="submit"
                                    variant="outline"
                                    onClick={() => navigate(-1)}
                                >
                                    Vissza
                                </Button>
                            </div>
                        </CardContent>
                    </Card>
                    <div className="mt-5">
                        <TaskList worksheetId={data.id} />
                    </div>
                    <div className="mt-5">
                        <InventoryMovementsList
                            title={"Anyagok"}
                            referenceType={"worksheets"}
                            referenceId={data.id}
                        />
                    </div>
                    <ActivityFeed
                        resourceId={data.id}
                        resourceType="worksheets"
                    />
                </>
            ) : null}
        </>
    );
}
