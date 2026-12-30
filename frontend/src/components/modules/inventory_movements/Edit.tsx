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

import React, { useCallback, useEffect } from "react";
import type { z } from "zod";
import type { inventoryMovementFormSchema } from "./lib/schemas";
import { Button, FieldErrorV2, Input } from "@/components/ui";
import { ConditionalCard } from "@/components/ui/card.tsx";
import { useAppDispatch } from "@/store/hooks.ts";
import {
    create,
    get,
    select_list,
} from "@/components/modules/inventory_movements/lib/slice.ts";
import { useNavigate, useParams } from "react-router";
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select.tsx";
import { type SelectOptionList } from "@/lib/interface.ts";
import type {
    InventoryMovement,
    InventoryMovementError,
} from "./lib/interface";
import { handleApiResult } from "@/lib/api/handleApiResult";
import { useNumberInput } from "@/hooks/use_number_input.ts";
import { formatNumber, parseNumber } from "@/lib/utils.ts";
import { Dialog, DialogContent, DialogTitle } from "@/components/ui/dialog.tsx";
import InventoryEdit from "@/components/modules/inventory/Edit.tsx";
import type { Inventory } from "../inventory/lib/interface";
import { Plus } from "lucide-react";
import {
    Field,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from "@/components/ui/field";

interface EditProps {
    showCard?: boolean;
    onSuccess?: (inventory_movement: InventoryMovement) => void;
    referenceType?: "worksheets" | "inventory";
}

type InventoryMovementFormState = z.infer<typeof inventoryMovementFormSchema>;

export default function Edit({
    showCard = true,
    onSuccess = undefined,
    referenceType,
}: EditProps) {
    const params = useParams();
    const referenceId = React.useMemo(
        () => params["referenceId"] ?? "",
        [params],
    );
    const [form, setForm] = React.useState<InventoryMovementFormState>({
        inventory_id: referenceType === "inventory" ? referenceId : "",
        movement_type: referenceType === "worksheets" ? "out" : "",
        tax_id: "",
    });
    const [taxList, setTaxList] = React.useState<SelectOptionList>([]);
    React.useState<SelectOptionList>([]);
    const [inventoryIdList, setInventoryIdList] =
        React.useState<SelectOptionList>([]);
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const [errors, setErrors] = React.useState<InventoryMovementError | null>(
        null,
    );
    const isInvalidField = (field: keyof InventoryMovementError) =>
        typeof errors?.[field] === "string";
    const resetError = (field: keyof InventoryMovementError) => {
        setErrors((previous) =>
            previous ? { ...previous, [field]: null } : previous,
        );
    };
    const id = React.useMemo(() => params["id"] ?? "", [params]);
    const quantity = useNumberInput({
        showThousandSeparator: true,
        decimalPlaces: 2,
        allowEmpty: true,
    });
    const unitPrice = useNumberInput({
        showThousandSeparator: true,
        decimalPlaces: 2,
        allowEmpty: true,
    });
    const totalPrice = React.useMemo(() => {
        const tpQuantity = quantity.getNumericValue();
        const tpUnitPrice = unitPrice.getNumericValue();
        if (!isNaN(tpQuantity) && !isNaN(tpUnitPrice)) {
            return formatNumber(Math.abs(tpQuantity) * tpUnitPrice);
        }
        return null;
    }, [quantity, unitPrice]);

    const [openNewInventoryDialog, setOpenNewInventoryDialog] =
        React.useState(false);

    function setFormField<Key extends keyof InventoryMovementFormState>(
        field: Key,
        value: InventoryMovementFormState[Key],
    ) {
        setForm((previous) => ({ ...previous, [field]: value }));
    }

    const loadLists = useCallback(() => {
        return Promise.all([
            referenceType !== "inventory" &&
                dispatch(select_list({ list: "inventory" }))
                    .unwrap()
                    .then((result) =>
                        handleApiResult(result, {
                            onSuccess: ({ data }) =>
                                setInventoryIdList(data ?? []),
                        }),
                    )
                    .catch(() => undefined),
            dispatch(select_list({ list: "taxes" }))
                .unwrap()
                .then((result) =>
                    handleApiResult(result, {
                        onSuccess: ({ data }) => setTaxList(data ?? []),
                    }),
                )
                .catch(() => undefined),
        ]);
    }, [dispatch, referenceType]);

    const handleEditInventorySuccess = async (inventory: Inventory) => {
        return loadLists().then(() => {
            setTimeout(() => {
                setFormField("inventory_id", inventory.id);
            }, 0);
            setOpenNewInventoryDialog(false);
        });
    };

    useEffect(() => {
        loadLists().then(() => {
            if (typeof id === "string" && id.length === 36) {
                dispatch(get({ uuid: id }))
                    .unwrap()
                    .then((result) => {
                        handleApiResult(result, {
                            onSuccess: ({ data }) => {
                                if (data) {
                                    setForm((previous) => ({
                                        ...previous,
                                        inventory_id: data.inventory_id,
                                        movement_type: data.movement_type,
                                        tax_id: data.tax_id,
                                    }));
                                    quantity.setValue(
                                        data.quantity
                                            ? data.quantity.toString()
                                            : "",
                                    );
                                    unitPrice.setValue(data.unit_price ?? "");
                                }
                            },
                        });
                    })
                    .catch(() => undefined);
            }
        });
        // quantity is intentionally omitted to avoid infinite loops
        // They are only used to set initial values and don't need to trigger re-runs
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [dispatch, id, loadLists]);

    const handleSubmit = useCallback(
        (e: React.SubmitEvent) => {
            e.preventDefault();
            dispatch(
                create({
                    input: {
                        id: null,
                        ...form,
                        quantity: !isNaN(quantity.getNumericValue())
                            ? quantity.getNumericValue().toString()
                            : "",
                        reference_type:
                            referenceType === "worksheets" ? referenceType : "",
                        reference_id:
                            referenceType === "worksheets" ? referenceId : "",
                        unit_price: !isNaN(unitPrice.getNumericValue())
                            ? unitPrice.getNumericValue().toString()
                            : "",
                        total_price:
                            typeof totalPrice === "string"
                                ? parseNumber(totalPrice).toString()
                                : "",
                    },
                }),
            )
                .unwrap()
                .then((result) => {
                    handleApiResult(result, {
                        onSuccess: ({ data }) => {
                            if (typeof onSuccess === "function" && data) {
                                onSuccess(data);
                            } else {
                                navigate(-1);
                            }
                        },
                        onFieldErrors: setErrors,
                    });
                })
                .catch(() => undefined);
        },
        [
            dispatch,
            form,
            quantity,
            referenceType,
            referenceId,
            unitPrice,
            totalPrice,
            onSuccess,
            navigate,
        ],
    );

    return (
        <>
            <Dialog
                open={openNewInventoryDialog}
                onOpenChange={setOpenNewInventoryDialog}
            >
                <DialogContent>
                    <DialogTitle>Raktárkészlet létrehozása</DialogTitle>
                    <InventoryEdit
                        showCard={false}
                        createOnly
                        onSuccess={handleEditInventorySuccess}
                        onCancel={() => setOpenNewInventoryDialog(false)}
                    />
                </DialogContent>
            </Dialog>
            <ConditionalCard showCard={showCard} className={"max-w-lg mx-auto"}>
                <form
                    onSubmit={handleSubmit}
                    className="space-y-4"
                    autoComplete={"off"}
                >
                    <FieldSet>
                        <FieldLegend>
                            {`Készletmozgás ${id ? "módosítás" : "létrehozás"}`}
                        </FieldLegend>
                        <FieldGroup>
                            {referenceType !== "inventory" && (
                                <>
                                    <Field
                                        data-invalid={isInvalidField(
                                            "inventory_id",
                                        )}
                                    >
                                        <div className="flex items-center w-full">
                                            <div className="flex flex-1 items-center">
                                                <FieldLabel
                                                    htmlFor="inventory_id"
                                                    required
                                                >
                                                    Raktárkészlet
                                                </FieldLabel>
                                            </div>
                                            <div className="flex items-center">
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    onClick={() =>
                                                        setOpenNewInventoryDialog(
                                                            true,
                                                        )
                                                    }
                                                >
                                                    <Plus />
                                                </Button>
                                            </div>
                                        </div>
                                        <Select
                                            disabled={
                                                inventoryIdList.length === 0
                                            }
                                            value={form.inventory_id}
                                            onValueChange={(val) => {
                                                resetError("inventory_id");
                                                setFormField(
                                                    "inventory_id",
                                                    val,
                                                );
                                            }}
                                        >
                                            <SelectTrigger
                                                className={"w-full"}
                                                aria-invalid={isInvalidField(
                                                    "inventory_id",
                                                )}
                                            >
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent>
                                                {inventoryIdList.map(
                                                    (inventoryIdListItem) => (
                                                        <SelectItem
                                                            key={
                                                                inventoryIdListItem.value
                                                            }
                                                            value={
                                                                inventoryIdListItem.value
                                                            }
                                                        >
                                                            {
                                                                inventoryIdListItem.title
                                                            }
                                                        </SelectItem>
                                                    ),
                                                )}
                                            </SelectContent>
                                        </Select>
                                        <FieldErrorV2
                                            error={errors?.inventory_id}
                                        />
                                    </Field>
                                </>
                            )}

                            <Field data-invalid={isInvalidField("quantity")}>
                                <FieldLabel htmlFor="quantity" required>
                                    Mennyiség
                                </FieldLabel>
                                <Input
                                    id="quantity"
                                    type="text"
                                    placeholder="10"
                                    value={quantity.displayValue}
                                    onChange={(e) => {
                                        resetError("quantity");
                                        quantity.handleInputChangeWithCursor(
                                            e.target.value,
                                            e.target,
                                        );
                                    }}
                                    aria-invalid={isInvalidField("quantity")}
                                />
                                <FieldErrorV2 error={errors?.quantity} />
                            </Field>

                            <Field data-invalid={isInvalidField("unit_price")}>
                                <FieldLabel htmlFor="unit_price">
                                    Egységár (nettó)
                                </FieldLabel>
                                <Input
                                    id="unit_price"
                                    type="text"
                                    placeholder="1 000,00"
                                    value={unitPrice.displayValue}
                                    onChange={(e) => {
                                        resetError("unit_price");
                                        unitPrice.handleInputChangeWithCursor(
                                            e.target.value,
                                            e.target,
                                        );
                                    }}
                                    aria-invalid={isInvalidField("unit_price")}
                                />
                                <FieldErrorV2 error={errors?.unit_price} />
                            </Field>

                            <Field data-invalid={isInvalidField("total_price")}>
                                <FieldLabel htmlFor="total_price">
                                    Összesen (nettó)
                                </FieldLabel>
                                <Input
                                    id="total_price"
                                    type="text"
                                    value={totalPrice ?? ""}
                                    disabled={true}
                                    aria-invalid={isInvalidField("total_price")}
                                />
                                <FieldErrorV2 error={errors?.total_price} />
                            </Field>

                            <Field data-invalid={isInvalidField("tax_id")}>
                                <FieldLabel htmlFor="tax_id" required>
                                    Adó
                                </FieldLabel>
                                <Select
                                    value={form.tax_id}
                                    onValueChange={(val) => {
                                        resetError("tax_id");
                                        setFormField("tax_id", val);
                                    }}
                                >
                                    <SelectTrigger
                                        className={"w-full"}
                                        aria-invalid={isInvalidField("tax_id")}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {taxList.map((tax) => (
                                            <SelectItem
                                                key={tax.value}
                                                value={tax.value}
                                            >
                                                {tax.title}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                                <FieldErrorV2 error={errors?.tax_id} />
                            </Field>
                            <Field
                                data-invalid={isInvalidField("movement_type")}
                            >
                                <FieldLabel htmlFor="movement_type" required>
                                    Művelet
                                </FieldLabel>
                                <Select
                                    value={form.movement_type}
                                    onValueChange={(val) => {
                                        resetError("movement_type");
                                        setFormField("movement_type", val);
                                    }}
                                    disabled={referenceType === "worksheets"}
                                >
                                    <SelectTrigger
                                        className={"w-full"}
                                        aria-invalid={isInvalidField(
                                            "movement_type",
                                        )}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="in">
                                            Bevétel
                                        </SelectItem>
                                        <SelectItem value="out">
                                            Kiadás
                                        </SelectItem>
                                    </SelectContent>
                                </Select>
                                <FieldErrorV2 error={errors?.movement_type} />
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                    <Field orientation="horizontal">
                        <div className="text-right mt-8 w-full">
                            <Button
                                className="mr-3"
                                variant="outline"
                                onClick={(e: React.MouseEvent) => {
                                    e.preventDefault();
                                    navigate(-1);
                                }}
                            >
                                Mégse
                            </Button>
                            <Button type="submit">
                                {id ? "Módosítás" : "Létrehozás"}
                            </Button>
                        </div>
                    </Field>
                </form>
            </ConditionalCard>
        </>
    );
}
