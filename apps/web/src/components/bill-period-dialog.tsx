import { useState, type FormEvent } from "react";
import { Button } from "./ui/button";
import { Dialog } from "./ui/dialog";
import { Input } from "./ui/input";

export type BillPeriod = { from?: string; to?: string };
type PeriodChoice = "current" | "month" | "year" | "custom";

function jakartaMonth() {
  const parts = new Intl.DateTimeFormat("en-GB", {
    timeZone: "Asia/Jakarta", year: "numeric", month: "2-digit",
  }).formatToParts(new Date());
  return `${parts.find((part) => part.type === "year")?.value}-${parts.find((part) => part.type === "month")?.value}`;
}

export function BillPeriodDialog({ currentPeriod, isExporting, onClose, onExport }: {
  currentPeriod: BillPeriod;
  isExporting: boolean;
  onClose: () => void;
  onExport: (period: BillPeriod) => void;
}) {
  const initialMonth = jakartaMonth();
  const [choice, setChoice] = useState<PeriodChoice>("current");
  const [month, setMonth] = useState(initialMonth);
  const [year, setYear] = useState(initialMonth.slice(0, 4));
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  const [error, setError] = useState("");

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    let period: BillPeriod = currentPeriod;
    if (choice === "month") {
      const match = /^(\d{4})-(0[1-9]|1[0-2])$/.exec(month);
      if (!match || Number(match[1]) < 1) {
        setError("Pilih bulan yang valid.");
        return;
      }
      const y = Number(match[1]);
      const m = Number(match[2]);
      const leap = y % 4 === 0 && (y % 100 !== 0 || y % 400 === 0);
      const last = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1];
      period = { from: `${month}-01`, to: `${month}-${last}` };
    } else if (choice === "year") {
      if (!/^\d{4}$/.test(year) || Number(year) < 1) {
        setError("Masukkan tahun dengan empat angka.");
        return;
      }
      period = { from: `${year}-01-01`, to: `${year}-12-31` };
    } else if (choice === "custom") {
      if (!from || !to || from > to) {
        setError("Isi kedua tanggal; tanggal akhir harus sama atau setelah tanggal awal.");
        return;
      }
      period = { from, to };
    }
    if (period.from && period.to && period.from > period.to) {
      setError("Filter Buku Piutang tidak valid: tanggal akhir harus sama atau setelah tanggal awal.");
      return;
    }
    setError("");
    onExport(period);
  }

  const options: { value: PeriodChoice; label: string }[] = [
    { value: "current", label: "Ikuti filter Buku Piutang" },
    { value: "month", label: "Bulanan" },
    { value: "year", label: "Tahunan" },
    { value: "custom", label: "Rentang tanggal" },
  ];

  return (
    <Dialog open onOpenChange={(open) => { if (!open && !isExporting) onClose(); }} title="Cetak Tagihan PDF" description="Pilih periode tanggal transaksi untuk tagihan yang belum lunas." maxWidth="max-w-lg">
      <form onSubmit={submit} className="space-y-4">
        <fieldset disabled={isExporting} className="space-y-3">
          <legend className="mb-2 text-sm font-semibold text-slate-800">Periode tagihan</legend>
          {options.map((option) => (
            <label key={option.value} className="flex items-center gap-2 text-sm text-slate-800 cursor-pointer">
              <input type="radio" name="bill-period" value={option.value} checked={choice === option.value} onChange={() => { setChoice(option.value); setError(""); }} />
              {option.label}
            </label>
          ))}
          {choice === "current" && (
            <p className="text-xs text-slate-500">{currentPeriod.from || currentPeriod.to ? `Filter aktif: ${currentPeriod.from || "awal"} s/d ${currentPeriod.to || "akhir"}.` : "Tidak ada filter tanggal aktif; semua tagihan belum lunas disertakan."}</p>
          )}
          {choice === "month" && <label className="block text-sm text-slate-700">Bulan<Input type="month" value={month} onChange={(event) => setMonth(event.target.value)} required className="mt-1" /></label>}
          {choice === "year" && <label className="block text-sm text-slate-700">Tahun<Input type="number" min="1" max="9999" step="1" value={year} onChange={(event) => setYear(event.target.value)} required className="mt-1" /></label>}
          {choice === "custom" && <div className="grid gap-3 sm:grid-cols-2">
            <label className="block text-sm text-slate-700">Dari tanggal<Input type="date" value={from} onChange={(event) => setFrom(event.target.value)} required className="mt-1" /></label>
            <label className="block text-sm text-slate-700">Sampai tanggal<Input type="date" value={to} onChange={(event) => setTo(event.target.value)} required className="mt-1" /></label>
          </div>}
        </fieldset>
        {error && <p role="alert" className="text-sm text-rose-700">{error}</p>}
        <p className="text-xs text-slate-500">Total PDF hanya mencakup tagihan belum lunas pada periode yang dipilih.</p>
        <div className="flex justify-end gap-2 border-t border-slate-100 pt-4">
          <Button variant="outline" onClick={onClose} disabled={isExporting}>Batal</Button>
          <Button type="submit" disabled={isExporting}>{isExporting ? "Menyiapkan PDF..." : "Cetak PDF"}</Button>
        </div>
      </form>
    </Dialog>
  );
}
