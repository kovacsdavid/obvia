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
import type { productFormSchema } from "./lib/schemas";
import { Button, FieldErrorV2, Input } from "@/components/ui";
import { useAppDispatch } from "@/store/hooks.ts";
import {
    create,
    get,
    select_list,
    update,
} from "@/components/modules/products/lib/slice.ts";
import { type SelectOptionList } from "@/lib/interface.ts";
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select.tsx";
import { useNavigate } from "react-router";
import { useParams } from "react-router";
import { ConditionalCard } from "@/components/ui/card.tsx";
import type { Product, ProductError } from "./lib/interface";
import { handleApiResult } from "@/lib/api/handleApiResult";
import { toast } from "@/components/ui/toast-lib";
import {
    Field,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from "@/components/ui/field";

interface EditProps {
    showCard?: boolean;
    createOnly?: boolean;
    onSuccess?: (products: Product) => void;
    onCancel?: () => void;
}

type ProductFormState = z.infer<typeof productFormSchema>;

export default function Edit({
    showCard = true,
    createOnly = false,
    onSuccess = undefined,
    onCancel = undefined,
}: EditProps) {
    const [form, setForm] = React.useState<ProductFormState>({
        name: "",
        description: "",
        unit_of_measure_id: "",
        new_unit_of_measure: "",
        status: "active",
    });
    const [unitsOfMeasureList, setUnitsOfMeasureList] =
        React.useState<SelectOptionList>([]);
    const [errors, setErrors] = React.useState<ProductError | null>(null);
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const params = useParams();
    const id = createOnly ? null : (params["id"] ?? null);

    function setFormField<Key extends keyof ProductFormState>(
        field: Key,
        value: ProductFormState[Key],
    ) {
        setForm((previous) => ({ ...previous, [field]: value }));
    }

    const handleCreate = async () => {
        const result = await dispatch(
            create({
                input: {
                    ...form,
                    id,
                },
            }),
        ).unwrap();
        handleApiResult(result, {
            onSuccess: ({ data }) => {
                toast.add({
                    type: "success",
                    title: "A mentés sikeresen megtörtént!",
                });
                if (onSuccess) {
                    onSuccess(data);
                } else {
                    navigate(`/termek/reszletek/${data.id}`);
                }
            },
            onFieldErrors: setErrors,
        });
    };

    const handleCancel = useCallback(
        (e: React.MouseEvent) => {
            e.preventDefault();
            if (typeof onCancel === "function") {
                onCancel();
            } else {
                navigate(-1);
            }
        },
        [navigate, onCancel],
    );

    const handleUpdate = async () => {
        const result = await dispatch(
            update({
                input: {
                    ...form,
                    id,
                },
            }),
        ).unwrap();
        handleApiResult(result, {
            onSuccess: ({ data }) => {
                toast.add({
                    type: "success",
                    title: "A mentés sikeresen megtörtént!",
                });
                navigate(`/termek/reszletek/${data.id}`);
            },
            onFieldErrors: setErrors,
        });
    };

    useEffect(() => {
        const listRequest = dispatch(select_list({ list: "units_of_measure" }));
        listRequest
            .unwrap()
            .then((result) => {
                handleApiResult(result, {
                    onSuccess: ({ data }) => setUnitsOfMeasureList(data ?? []),
                });
            })
            .catch(() => undefined);
        const getRequest =
            typeof id === "string" ? dispatch(get({ uuid: id })) : null;
        getRequest
            ?.unwrap()
            .then((result) => {
                handleApiResult(result, {
                    onSuccess: ({ data }) => {
                        if (data) {
                            setForm((previous) => ({
                                ...previous,
                                name: data.name,
                                description: data.description ?? "",
                                unit_of_measure_id: data.unit_of_measure_id,
                                status: data.status,
                            }));
                        }
                    },
                });
            })
            .catch(() => undefined);
        return () => {
            listRequest.abort();
            getRequest?.abort();
        };
    }, [dispatch, id]);

    const resetError = (field: keyof ProductError) => {
        setErrors((previous) =>
            previous ? { ...previous, [field]: null } : previous,
        );
    };
    const isInvalidField = (field: keyof ProductError) =>
        typeof errors?.[field] === "string";

    const handleSubmit = async (e: React.SubmitEvent) => {
        e.preventDefault();
        try {
            if (typeof id === "string") await handleUpdate();
            else await handleCreate();
        } catch {
            return;
        }
    };

    return (
        <>
            <ConditionalCard showCard={showCard} className={"max-w-lg mx-auto"}>
                <form
                    onSubmit={handleSubmit}
                    className="space-y-4"
                    autoComplete={"off"}
                >
                    <FieldSet>
                        <FieldLegend>
                            {`Termék ${id ? "módosítás" : "létrehozás"}`}
                        </FieldLegend>
                        <FieldGroup>
                            <Field data-invalid={isInvalidField("name")}>
                                <FieldLabel htmlFor="name" required>
                                    Név
                                </FieldLabel>
                                <Input
                                    id="name"
                                    type="text"
                                    value={form.name}
                                    onChange={(e) => {
                                        resetError("name");
                                        setFormField("name", e.target.value);
                                    }}
                                    aria-invalid={isInvalidField("name")}
                                />
                                <FieldErrorV2 error={errors?.name} />
                            </Field>
                            <Field data-invalid={isInvalidField("description")}>
                                <FieldLabel htmlFor="description">
                                    Leírás
                                </FieldLabel>
                                <Input
                                    id="description"
                                    type="text"
                                    value={form.description}
                                    onChange={(e) => {
                                        resetError("description");
                                        setFormField(
                                            "description",
                                            e.target.value,
                                        );
                                    }}
                                    aria-invalid={isInvalidField("description")}
                                />
                                <FieldErrorV2 error={errors?.description} />
                            </Field>
                            <Field
                                data-invalid={isInvalidField(
                                    "unit_of_measure_id",
                                )}
                            >
                                <FieldLabel
                                    htmlFor="unit_of_measure_id"
                                    required
                                >
                                    Mértékegység
                                </FieldLabel>
                                <Select
                                    value={form.unit_of_measure_id}
                                    onValueChange={(val) => {
                                        resetError("unit_of_measure_id");
                                        setFormField("unit_of_measure_id", val);
                                    }}
                                >
                                    <SelectTrigger
                                        id="unit_of_measure_id"
                                        className={"w-full"}
                                        aria-invalid={isInvalidField(
                                            "unit_of_measure_id",
                                        )}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        {unitsOfMeasureList.map(
                                            (unit_of_measure) => {
                                                return (
                                                    <SelectItem
                                                        key={
                                                            unit_of_measure.value
                                                        }
                                                        value={
                                                            unit_of_measure.value
                                                        }
                                                    >
                                                        {unit_of_measure.title}
                                                    </SelectItem>
                                                );
                                            },
                                        )}
                                        <SelectItem value="other">
                                            Egyéb
                                        </SelectItem>
                                    </SelectContent>
                                </Select>
                                <FieldErrorV2
                                    error={errors?.unit_of_measure_id}
                                />
                            </Field>

                            {form.unit_of_measure_id === "other" ? (
                                <>
                                    <Field
                                        data-invalid={isInvalidField(
                                            "new_unit_of_measure",
                                        )}
                                    >
                                        <FieldLabel
                                            htmlFor="new_unit_of_measure"
                                            required
                                        >
                                            Egyéb mértékegység
                                        </FieldLabel>
                                        <Input
                                            id="new_unit_of_measure"
                                            type="text"
                                            value={form.new_unit_of_measure}
                                            onChange={(e) => {
                                                resetError(
                                                    "new_unit_of_measure",
                                                );
                                                setFormField(
                                                    "new_unit_of_measure",
                                                    e.target.value,
                                                );
                                            }}
                                            aria-invalid={isInvalidField(
                                                "new_unit_of_measure",
                                            )}
                                        />
                                        <FieldErrorV2
                                            error={errors?.new_unit_of_measure}
                                        />
                                    </Field>
                                </>
                            ) : null}
                            <Field data-invalid={isInvalidField("status")}>
                                <FieldLabel htmlFor="status" required>
                                    Státusz
                                </FieldLabel>
                                <Select
                                    value={form.status}
                                    onValueChange={(val) => {
                                        resetError("status");
                                        setFormField("status", val);
                                    }}
                                >
                                    <SelectTrigger
                                        className={"w-full"}
                                        aria-invalid={isInvalidField("status")}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="active">
                                            Aktív
                                        </SelectItem>
                                        <SelectItem value="inactive">
                                            Inaktív
                                        </SelectItem>
                                    </SelectContent>
                                </Select>
                                <FieldErrorV2 error={errors?.status} />
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                    <Field orientation="horizontal">
                        <div className="text-right mt-8 w-full">
                            <Button
                                className="mr-3"
                                variant="outline"
                                onClick={handleCancel}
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
