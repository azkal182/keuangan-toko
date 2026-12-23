use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct UnpaidBillItem {
    pub effective_date: Option<NaiveDate>,
    pub description: String,
    pub quantity: Option<String>,
    pub unit_price_idr: Option<i64>,
    pub debit_idr: i64,
    pub allocated_idr: i64,
    pub remaining_idr: i64,
}

#[derive(Debug, Clone)]
pub struct CustomerBillData {
    pub customer_id: Uuid,
    pub customer_code: Option<String>,
    pub customer_name: String,
    pub customer_address: Option<String>,
    pub printed_at: DateTime<Utc>,
    pub items: Vec<UnpaidBillItem>,
}

pub struct StatementItem {
    pub date: NaiveDate,
    pub description: String,
    pub debit_idr: i64,
    pub credit_idr: i64,
}

pub struct StatementData {
    pub customer_name: String,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub opening_idr: i64,
    pub unknown_count: i64,
    pub items: Vec<StatementItem>,
}

pub fn generate_statement_pdf(statement: &StatementData) -> Vec<u8> {
    fn amount(value: i128) -> String {
        let digits = value.abs().to_string();
        let mut result = String::new();
        if value < 0 {
            result.push('-');
        }
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                result.push('.');
            }
            result.push(c);
        }
        result
    }
    fn text(stream: &mut String, x: f32, y: f32, font: &str, size: f32, value: &str) {
        stream.push_str(&format!(
            "BT /{font} {size} Tf 1 0 0 1 {x:.2} {y:.2} Tm ({}) Tj ET\n",
            sanitize_pdf_text(value)
        ));
    }
    fn right(stream: &mut String, x: f32, y: f32, value: &str) {
        text(
            stream,
            x - helvetica_text_width(value, 8.0, false),
            y,
            "F1",
            8.0,
            value,
        );
    }
    fn heading(stream: &mut String, s: &StatementData, continuation: bool) -> f32 {
        text(
            stream,
            30.0,
            805.0,
            "F2",
            13.0,
            "PIUTANG REZA PUTRA - LAPORAN MUTASI",
        );
        text(
            stream,
            30.0,
            787.0,
            "F1",
            9.0,
            &format!(
                "Pelanggan: {}",
                s.customer_name.chars().take(65).collect::<String>()
            ),
        );
        text(
            stream,
            30.0,
            773.0,
            "F1",
            9.0,
            &format!(
                "Periode: {} s/d {}{}",
                s.from.format("%d/%m/%Y"),
                s.to.format("%d/%m/%Y"),
                if continuation { " (lanjutan)" } else { "" }
            ),
        );
        if s.unknown_count > 0 {
            text(
                stream,
                30.0,
                758.0,
                "F2",
                8.0,
                &format!(
                    "{} transaksi tanpa tanggal tidak termasuk saldo dan mutasi laporan.",
                    s.unknown_count
                ),
            );
        }
        text(
            stream,
            30.0,
            746.0,
            "F1",
            7.5,
            "Berdasarkan ledger saat dicetak; transaksi bertanggal lampau dapat mengubah laporan.",
        );
        text(stream, 30.0, 733.0, "F2", 8.0, "Tanggal");
        text(stream, 100.0, 733.0, "F2", 8.0, "Uraian");
        text(stream, 320.0, 733.0, "F2", 8.0, "Debit (Rp)");
        text(stream, 405.0, 733.0, "F2", 8.0, "Kredit (Rp)");
        text(stream, 495.0, 733.0, "F2", 8.0, "Saldo (Rp)");
        stream.push_str("0.6 w 30 726 m 565 726 l S\n");
        710.0
    }
    let mut pages = Vec::new();
    let mut stream = String::new();
    let mut y = heading(&mut stream, statement, false);
    let mut balance = i128::from(statement.opening_idr);
    text(&mut stream, 100.0, y, "F2", 8.0, "Saldo awal");
    right(&mut stream, 565.0, y, &amount(balance));
    y -= 19.0;
    for item in &statement.items {
        if y < 70.0 {
            pages.push(stream);
            stream = String::new();
            y = heading(&mut stream, statement, true);
        }
        balance += i128::from(item.debit_idr) - i128::from(item.credit_idr);
        text(
            &mut stream,
            30.0,
            y,
            "F1",
            8.0,
            &item.date.format("%d/%m/%Y").to_string(),
        );
        text(
            &mut stream,
            100.0,
            y,
            "F1",
            8.0,
            &item.description.chars().take(35).collect::<String>(),
        );
        right(&mut stream, 385.0, y, &amount(i128::from(item.debit_idr)));
        right(&mut stream, 475.0, y, &amount(i128::from(item.credit_idr)));
        right(&mut stream, 565.0, y, &amount(balance));
        y -= 19.0;
    }
    if y < 70.0 {
        pages.push(stream);
        stream = String::new();
        y = heading(&mut stream, statement, true);
    }
    text(&mut stream, 100.0, y, "F2", 8.0, "Saldo akhir");
    right(&mut stream, 565.0, y, &amount(balance));
    pages.push(stream);
    assemble_pdf_document(595.28, 841.89, pages)
}

fn sanitize_pdf_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

pub fn format_idr_dots(val: i64) -> String {
    let is_neg = val < 0;
    let s = val.abs().to_string();
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    if is_neg { format!("-{}", out) } else { out }
}

fn helvetica_char_width(c: char, is_bold: bool) -> f32 {
    match c {
        '0'..='9' => 556.0,
        '.' | ',' | ':' | ';' => 278.0,
        '-' => 333.0,
        ' ' => 278.0,
        '(' | ')' => 333.0,
        '[' | ']' => 333.0,
        '/' | '\\' => 278.0,
        'R' => {
            if is_bold {
                722.0
            } else {
                667.0
            }
        }
        'p' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'a' => 556.0,
        'b' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'c' => {
            if is_bold {
                556.0
            } else {
                500.0
            }
        }
        'd' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'e' => 556.0,
        'f' => {
            if is_bold {
                333.0
            } else {
                278.0
            }
        }
        'g' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'h' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'i' | 'j' | 'l' => {
            if is_bold {
                278.0
            } else {
                222.0
            }
        }
        'k' => {
            if is_bold {
                556.0
            } else {
                500.0
            }
        }
        'm' => {
            if is_bold {
                889.0
            } else {
                833.0
            }
        }
        'n' | 'o' | 'q' | 'u' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'r' => {
            if is_bold {
                389.0
            } else {
                333.0
            }
        }
        's' => {
            if is_bold {
                556.0
            } else {
                500.0
            }
        }
        't' => {
            if is_bold {
                333.0
            } else {
                278.0
            }
        }
        'v' | 'x' | 'y' | 'z' => {
            if is_bold {
                556.0
            } else {
                500.0
            }
        }
        'w' => {
            if is_bold {
                778.0
            } else {
                722.0
            }
        }
        'A' | 'B' | 'K' | 'N' | 'U' | 'V' | 'X' | 'Y' => {
            if is_bold {
                722.0
            } else {
                667.0
            }
        }
        'C' | 'D' | 'H' => 722.0,
        'E' | 'P' | 'S' => 667.0,
        'F' | 'T' | 'Z' => 611.0,
        'G' | 'O' | 'Q' => 778.0,
        'I' => 278.0,
        'J' => {
            if is_bold {
                556.0
            } else {
                500.0
            }
        }
        'L' => {
            if is_bold {
                611.0
            } else {
                556.0
            }
        }
        'M' => 833.0,
        'W' => 944.0,
        _ => 500.0,
    }
}

pub fn helvetica_text_width(text: &str, font_size: f32, is_bold: bool) -> f32 {
    let units: f32 = text.chars().map(|c| helvetica_char_width(c, is_bold)).sum();
    units * font_size / 1000.0
}

pub fn generate_customer_bill_pdf(bill: &CustomerBillData) -> Vec<u8> {
    // Dimensi halaman A4: 595.28 pt x 841.89 pt
    let page_width = 595.28_f32;
    let page_height = 841.89_f32;
    let margin_left = 28.0_f32;
    let margin_right = 567.0_f32; // lebar tabel = 539 pt

    // Kolom tabel: No (20), Tanggal (52), Uraian (125), Qty (28), Harga (56), Debet (64), Kredit (64), Saldo Berjalan (130) = 539 pt
    let col_x = [
        margin_left,         // No: 28.0 (lebar 20)
        margin_left + 20.0,  // Tanggal: 48.0 (lebar 52)
        margin_left + 72.0,  // Uraian: 100.0 (lebar 125)
        margin_left + 197.0, // Qty: 225.0 (lebar 28)
        margin_left + 225.0, // Harga: 253.0 (lebar 56)
        margin_left + 281.0, // Debet: 309.0 (lebar 64)
        margin_left + 345.0, // Kredit: 373.0 (lebar 64)
        margin_left + 409.0, // Saldo Berjalan: 437.0 (lebar 130 s/d 567.0)
        margin_right,        // Ujung kanan: 567.0
    ];

    let row_height = 18.0_f32;
    let bottom_limit = 70.0_f32; // Batas bawah sebelum ganti halaman

    // Siapkan halaman-halaman (tiap halaman berisi potongan konten PDF stream)
    let mut pages_content: Vec<String> = Vec::new();
    let mut current_page_stream = String::new();

    let mut current_y = 800.0_f32;

    // Helper untuk header halaman pertama
    let draw_first_page_header = |stream: &mut String, y: &mut f32| {
        // Kop Toko
        stream.push_str("0.05 0.1 0.2 rg\n"); // Slate gelap
        stream.push_str("BT /F2 15 Tf ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (PIUTANG REZA PUTRA) Tj ET\n",
            margin_left, *y
        ));
        *y -= 14.0;

        stream.push_str("0.35 0.4 0.45 rg\n");
        stream.push_str("BT /F1 9 Tf ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (Sistem Pencatatan Pembukuan & Piutang Pelanggan) Tj ET\n",
            margin_left, *y
        ));
        *y -= 14.0;

        // Garis batas kop
        stream.push_str("0.8 0.85 0.9 RG 1.5 w ");
        stream.push_str(&format!(
            "{:.2} {:.2} m {:.2} {:.2} l S\n",
            margin_left, *y, margin_right, *y
        ));
        *y -= 18.0;

        // Judul Dokumen
        stream.push_str("0.08 0.35 0.25 rg\n"); // Emerald gelap
        stream.push_str("BT /F2 13 Tf ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (RINCIAN TAGIHAN PIUTANG BELUM LUNAS) Tj ET\n",
            margin_left, *y
        ));
        *y -= 14.0;

        // Kotak Informasi Pelanggan & Tanggal Cetak
        let box_y = *y - 50.0;
        let box_height = 50.0;
        stream.push_str("0.96 0.98 1.0 rg 0.82 0.88 0.95 RG 0.75 w ");
        stream.push_str(&format!(
            "{:.2} {:.2} {:.2} {:.2} re B\n",
            margin_left,
            box_y,
            margin_right - margin_left,
            box_height
        ));

        // Teks Informasi Pelanggan (Kolom Kiri)
        let cust_code = bill.customer_code.as_deref().unwrap_or("-");
        let cust_addr = bill.customer_address.as_deref().unwrap_or("-");
        let print_date_str = bill.printed_at.format("%d/%m/%Y %H:%M WIB").to_string();

        stream.push_str("0.1 0.15 0.2 rg\n");
        stream.push_str("BT /F2 9.5 Tf ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (Pelanggan : {}) Tj ET\n",
            margin_left + 8.0,
            *y - 14.0,
            sanitize_pdf_text(&bill.customer_name)
        ));
        stream.push_str("BT /F1 8.5 Tf ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (Kode : {}   |   Alamat : {}) Tj ET\n",
            margin_left + 8.0,
            *y - 27.0,
            sanitize_pdf_text(cust_code),
            sanitize_pdf_text(cust_addr)
        ));

        // Teks Informasi Dokumen (Kolom Kanan)
        stream.push_str("BT /F1 8.5 Tf ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (Tanggal Cetak : {}) Tj ET\n",
            margin_left + 330.0,
            *y - 14.0,
            print_date_str
        ));
        stream.push_str("BT /F2 8.5 Tf 0.8 0.1 0.1 rg ");
        stream.push_str(&format!(
            "{:.2} {:.2} Td (Status : Tagihan Belum Lunas) Tj ET\n",
            margin_left + 330.0,
            *y - 27.0
        ));

        *y -= 62.0;
    };

    // Helper untuk header tabel di tiap halaman
    let draw_table_header = |stream: &mut String, y: &mut f32| {
        let th_height = 20.0_f32;
        *y -= th_height;

        // Background header tabel (Slate 800)
        stream.push_str("0.12 0.18 0.25 rg 0.12 0.18 0.25 RG 0.5 w ");
        stream.push_str(&format!(
            "{:.2} {:.2} {:.2} {:.2} re B\n",
            margin_left,
            *y,
            margin_right - margin_left,
            th_height
        ));

        // Teks header tabel (Rata Tengah / Centered)
        stream.push_str("1.0 1.0 1.0 rg BT /F2 8.5 Tf\n");
        let th_y = *y + 6.0;

        // No (Center)
        let no_th_x = (col_x[0] + col_x[1] - helvetica_text_width("No", 8.5, true)) / 2.0;
        stream.push_str(&format!("{:.2} {:.2} Td (No) Tj\n", no_th_x, th_y));

        // Tanggal (Center)
        let tgl_th_x = (col_x[1] + col_x[2] - helvetica_text_width("Tanggal", 8.5, true)) / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Tanggal) Tj\n",
            tgl_th_x, th_y
        ));

        // Uraian Transaksi (Center)
        let uraian_th_x =
            (col_x[2] + col_x[3] - helvetica_text_width("Uraian Transaksi", 8.5, true)) / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Uraian Transaksi) Tj\n",
            uraian_th_x, th_y
        ));

        // Qty (Center)
        let qty_th_x = (col_x[3] + col_x[4] - helvetica_text_width("Qty", 8.5, true)) / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Qty) Tj\n",
            qty_th_x, th_y
        ));

        // Harga Satuan (Center)
        let harga_th_x =
            (col_x[4] + col_x[5] - helvetica_text_width("Harga Satuan", 8.5, true)) / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Harga Satuan) Tj\n",
            harga_th_x, th_y
        ));

        // Debet (Rp) (Center)
        let debet_th_x =
            (col_x[5] + col_x[6] - helvetica_text_width("Debet (Rp)", 8.5, true)) / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Debet \\(Rp\\)) Tj\n",
            debet_th_x, th_y
        ));

        // Kredit (Rp) (Center)
        let kredit_th_x =
            (col_x[6] + col_x[7] - helvetica_text_width("Kredit (Rp)", 8.5, true)) / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Kredit \\(Rp\\)) Tj\n",
            kredit_th_x, th_y
        ));

        // Saldo Berjalan (Rp) (Center)
        let saldo_th_x = (col_x[7] + margin_right
            - helvetica_text_width("Saldo Berjalan (Rp)", 8.5, true))
            / 2.0;
        stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm (Saldo Berjalan \\(Rp\\)) Tj\n",
            saldo_th_x, th_y
        ));

        stream.push_str("ET\n");
    };

    // Render halaman pertama
    draw_first_page_header(&mut current_page_stream, &mut current_y);
    draw_table_header(&mut current_page_stream, &mut current_y);

    let mut total_debit = 0_i64;
    let mut total_allocated = 0_i64;
    let mut total_remaining = 0_i64;

    if bill.items.is_empty() {
        // Tampilkan pesan kosong jika tidak ada piutang
        current_y -= row_height + 4.0;
        current_page_stream.push_str("0.98 0.98 0.98 rg 0.85 0.85 0.85 RG 0.5 w ");
        current_page_stream.push_str(&format!(
            "{:.2} {:.2} {:.2} {:.2} re B\n",
            margin_left,
            current_y,
            margin_right - margin_left,
            row_height + 4.0
        ));
        current_page_stream.push_str("0.2 0.5 0.3 rg BT /F2 9 Tf ");
        current_page_stream.push_str(&format!("{:.2} {:.2} Td (Tidak ada tagihan piutang belum lunas. Semua transaksi telah lunas.) Tj ET\n", margin_left + 14.0, current_y + 6.0));
    } else {
        for (idx, item) in bill.items.iter().enumerate() {
            total_debit += item.debit_idr;
            total_allocated += item.allocated_idr;
            total_remaining += item.remaining_idr;

            // Periksa apakah halaman penuh
            if current_y - row_height < bottom_limit {
                pages_content.push(current_page_stream);
                current_page_stream = String::new();
                current_y = 800.0;

                // Sub-header halaman lanjutan
                current_page_stream.push_str("0.3 0.35 0.4 rg BT /F2 9 Tf ");
                current_page_stream.push_str(&format!(
                    "{:.2} {:.2} Td (PIUTANG REZA PUTRA - RINCIAN TAGIHAN {} \\(Lanjutan\\)) Tj ET\n",
                    margin_left,
                    current_y,
                    sanitize_pdf_text(&bill.customer_name)
                ));
                current_y -= 8.0;

                draw_table_header(&mut current_page_stream, &mut current_y);
            }

            current_y -= row_height;

            // Background berselang-seling (Zebra striping)
            if idx % 2 == 1 {
                current_page_stream.push_str("0.96 0.97 0.98 rg 0.96 0.97 0.98 RG 0.5 w ");
                current_page_stream.push_str(&format!(
                    "{:.2} {:.2} {:.2} {:.2} re B\n",
                    margin_left,
                    current_y,
                    margin_right - margin_left,
                    row_height
                ));
            }

            // Garis pembatas baris
            current_page_stream.push_str("0.88 0.9 0.92 RG 0.4 w ");
            current_page_stream.push_str(&format!(
                "{:.2} {:.2} m {:.2} {:.2} l S\n",
                margin_left, current_y, margin_right, current_y
            ));

            // Isi Kolom Data
            let text_y = current_y + 5.0;
            current_page_stream.push_str("0.1 0.15 0.2 rg BT /F1 8 Tf\n");

            // 1. No
            let no_str = format!("{}", idx + 1);
            current_page_stream.push_str(&format!(
                "{:.2} {:.2} Td ({}) Tj\n",
                col_x[0] + 4.0,
                text_y,
                no_str
            ));

            // 2. Tanggal
            let date_str = item
                .effective_date
                .map(|d| d.format("%d/%m/%Y").to_string())
                .unwrap_or_else(|| "-".into());
            current_page_stream.push_str(&format!(
                "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
                col_x[1] + 3.0,
                text_y,
                date_str
            ));

            // 3. Uraian Transaksi (maksimal 26 karakter agar proporsional dan tidak menabrak batas kolom)
            let mut desc_clean = sanitize_pdf_text(&item.description);
            if desc_clean.chars().count() > 26 {
                desc_clean = format!("{}...", desc_clean.chars().take(23).collect::<String>());
            }
            current_page_stream.push_str(&format!(
                "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
                col_x[2] + 4.0,
                text_y,
                desc_clean
            ));

            // 4. Qty (Rata Kanan)
            let qty_clean = item.quantity.as_deref().unwrap_or("1");
            let qty_x = col_x[4] - 4.0 - helvetica_text_width(qty_clean, 8.0, false);
            current_page_stream.push_str(&format!(
                "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
                qty_x,
                text_y,
                sanitize_pdf_text(qty_clean)
            ));

            // 5. Harga Satuan (Rata Kanan)
            let price_str = item
                .unit_price_idr
                .map(format_idr_dots)
                .unwrap_or_else(|| "-".into());
            let price_x = col_x[5] - 5.0 - helvetica_text_width(&price_str, 8.0, false);
            current_page_stream.push_str(&format!(
                "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
                price_x, text_y, price_str
            ));

            // 6. Debet (Rata Kanan)
            let debit_str = format_idr_dots(item.debit_idr);
            let debit_x = col_x[6] - 5.0 - helvetica_text_width(&debit_str, 8.0, false);
            current_page_stream.push_str(&format!(
                "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
                debit_x, text_y, debit_str
            ));

            // 7. Kredit (Terbayar) (Rata Kanan)
            let alloc_str = if item.allocated_idr > 0 {
                format_idr_dots(item.allocated_idr)
            } else {
                "-".into()
            };
            let alloc_x = col_x[7] - 5.0 - helvetica_text_width(&alloc_str, 8.0, false);
            current_page_stream.push_str(&format!(
                "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
                alloc_x, text_y, alloc_str
            ));

            // 8. Saldo Berjalan (Warna Merah Bold, Rata Kanan)
            let rem_str = format_idr_dots(item.remaining_idr);
            let rem_x = margin_right - 6.0 - helvetica_text_width(&rem_str, 8.0, true);
            current_page_stream.push_str("ET\n"); // Akhiri font regular
            current_page_stream.push_str("0.75 0.1 0.1 rg BT /F2 8 Tf\n");
            current_page_stream.push_str(&format!(
                "{:.2} {:.2} Td ({}) Tj ET\n",
                rem_x, text_y, rem_str
            ));
        }

        // Baris Total Tabel
        current_y -= row_height + 2.0;
        current_page_stream.push_str("0.9 0.93 0.96 rg 0.7 0.75 0.8 RG 0.8 w ");
        current_page_stream.push_str(&format!(
            "{:.2} {:.2} {:.2} {:.2} re B\n",
            margin_left,
            current_y,
            margin_right - margin_left,
            row_height + 2.0
        ));

        let tot_y = current_y + 6.0;
        current_page_stream.push_str("0.05 0.1 0.15 rg BT /F2 8.5 Tf\n");
        current_page_stream.push_str(&format!(
            "{:.2} {:.2} Td (TOTAL SISA TAGIHAN) Tj\n",
            col_x[0] + 6.0,
            tot_y
        ));

        let tot_deb_str = format_idr_dots(total_debit);
        let tot_deb_x = col_x[6] - 5.0 - helvetica_text_width(&tot_deb_str, 8.5, true);
        current_page_stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
            tot_deb_x, tot_y, tot_deb_str
        ));

        let tot_alloc_str = format_idr_dots(total_allocated);
        let tot_alloc_x = col_x[7] - 5.0 - helvetica_text_width(&tot_alloc_str, 8.5, true);
        current_page_stream.push_str(&format!(
            "1 0 0 1 {:.2} {:.2} Tm ({}) Tj\n",
            tot_alloc_x, tot_y, tot_alloc_str
        ));
        current_page_stream.push_str("ET\n");

        let tot_rem_str = format!("Rp {}", format_idr_dots(total_remaining));
        let tot_rem_x = margin_right - 6.0 - helvetica_text_width(&tot_rem_str, 8.5, true);
        current_page_stream.push_str("0.8 0.05 0.05 rg BT /F2 8.5 Tf\n");
        current_page_stream.push_str(&format!(
            "{:.2} {:.2} Td ({}) Tj ET\n",
            tot_rem_x, tot_y, tot_rem_str
        ));
    }

    // Kotak Ringkasan Besar dan Tanda Tangan
    if current_y - 120.0 < bottom_limit {
        pages_content.push(current_page_stream);
        current_page_stream = String::new();
        current_y = 800.0;
    }

    current_y -= 45.0;
    let card_y = current_y;
    // Kotak total nominal terbilang / ringkas
    current_page_stream.push_str("0.97 0.98 1.0 rg 0.75 0.82 0.92 RG 0.8 w ");
    current_page_stream.push_str(&format!(
        "{:.2} {:.2} 320.0 38.0 re B\n",
        margin_left, card_y
    ));
    current_page_stream.push_str("0.1 0.2 0.3 rg BT /F1 8.5 Tf ");
    current_page_stream.push_str(&format!(
        "{:.2} {:.2} Td (Total yang harus dibayar oleh pelanggan:) Tj ET\n",
        margin_left + 10.0,
        card_y + 22.0
    ));
    current_page_stream.push_str("0.8 0.1 0.1 rg BT /F2 12 Tf ");
    current_page_stream.push_str(&format!(
        "{:.2} {:.2} Td (Rp {}) Tj ET\n",
        margin_left + 10.0,
        card_y + 8.0,
        format_idr_dots(total_remaining)
    ));

    // Area Tanda Tangan
    let sig_y = card_y - 20.0;
    current_page_stream.push_str("0.1 0.15 0.2 rg BT /F1 8.5 Tf\n");
    // Tanda tangan pelanggan
    current_page_stream.push_str(&format!(
        "{:.2} {:.2} Td (Penerima / Pelanggan,) Tj\n",
        margin_left + 40.0,
        sig_y
    ));
    current_page_stream.push_str(&format!(
        "1 0 0 1 {:.2} {:.2} Tm (\\( ......................................... \\)) Tj\n",
        margin_left + 20.0,
        sig_y - 45.0
    ));

    // Tanda tangan pengelola toko
    current_page_stream.push_str(&format!(
        "1 0 0 1 {:.2} {:.2} Tm (Hormat Kami, Kasir / Toko) Tj\n",
        margin_left + 360.0,
        sig_y
    ));
    current_page_stream.push_str(&format!(
        "1 0 0 1 {:.2} {:.2} Tm (\\( ......................................... \\)) Tj\n",
        margin_left + 340.0,
        sig_y - 45.0
    ));
    current_page_stream.push_str("ET\n");

    // Catatan kaki
    let note_y = sig_y - 65.0;
    current_page_stream.push_str("0.45 0.5 0.55 rg BT /F1 7.5 Tf ");
    current_page_stream.push_str(&format!("{:.2} {:.2} Td (* Surat rincian ini adalah bukti resmi kewajiban piutang yang tercatat pada sistem pembukuan toko.) Tj ET\n", margin_left, note_y));

    // Simpan halaman terakhir
    pages_content.push(current_page_stream);

    // Sekarang rakit dokumen PDF 1.4 lengkap
    assemble_pdf_document(page_width, page_height, pages_content)
}

fn assemble_pdf_document(page_width: f32, page_height: f32, pages_stream: Vec<String>) -> Vec<u8> {
    let mut out = Vec::new();
    let total_pages = pages_stream.len();

    // 1. Header PDF
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut object_offsets: Vec<usize> = Vec::new();
    let mut current_obj_id = 1;

    // Objek 1: Catalog
    object_offsets.push(out.len());
    let catalog = format!(
        "{} 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        current_obj_id
    );
    out.extend_from_slice(catalog.as_bytes());
    current_obj_id += 1;

    // Objek 2: Pages root
    // Page IDs: obj 3, obj 4, dst.
    let page_obj_ids: Vec<usize> = (0..total_pages).map(|i| 3 + i * 2).collect();
    let kids_str = page_obj_ids
        .iter()
        .map(|id| format!("{} 0 R", id))
        .collect::<Vec<_>>()
        .join(" ");
    object_offsets.push(out.len());
    let pages_root = format!(
        "{} 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
        current_obj_id, kids_str, total_pages
    );
    out.extend_from_slice(pages_root.as_bytes());

    // Objek Font F1 (Helvetica) dan F2 (Helvetica-Bold) diletakkan di akhir
    let font_f1_id = 3 + total_pages * 2;
    let font_f2_id = font_f1_id + 1;

    // Tulis objek Page dan Contents stream untuk tiap halaman
    for (i, mut stream_content) in pages_stream.into_iter().enumerate() {
        // Tambahkan nomor halaman di footer tiap halaman
        let footer_text = format!("Halaman {} dari {}", i + 1, total_pages);
        stream_content.push_str(&format!(
            "0.5 0.55 0.6 rg BT /F1 7.5 Tf 1 0 0 1 480.00 25.00 Tm ({}) Tj ET\n",
            footer_text
        ));

        let page_id = 3 + i * 2;
        let content_id = page_id + 1;

        // Objek Page
        object_offsets.push(out.len());
        let page_def = format!(
            "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 {} 0 R /F2 {} 0 R >> >> /Contents {} 0 R >>\nendobj\n",
            page_id, page_width, page_height, font_f1_id, font_f2_id, content_id
        );
        out.extend_from_slice(page_def.as_bytes());

        // Objek Content Stream
        object_offsets.push(out.len());
        let stream_bytes = stream_content.as_bytes();
        let content_def = format!(
            "{} 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n",
            content_id,
            stream_bytes.len(),
            stream_content
        );
        out.extend_from_slice(content_def.as_bytes());
    }

    // Objek Font F1
    object_offsets.push(out.len());
    let font_f1 = format!(
        "{} 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
        font_f1_id
    );
    out.extend_from_slice(font_f1.as_bytes());

    // Objek Font F2
    object_offsets.push(out.len());
    let font_f2 = format!(
        "{} 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>\nendobj\n",
        font_f2_id
    );
    out.extend_from_slice(font_f2.as_bytes());

    // XREF Table
    let xref_offset = out.len();
    let total_objects = font_f2_id;
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", total_objects + 1).as_bytes(),
    );

    for offset in object_offsets {
        out.extend_from_slice(format!("{:010} 00000 n \n", offset).as_bytes());
    }

    // Trailer
    let trailer = format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
        total_objects + 1,
        xref_offset
    );
    out.extend_from_slice(trailer.as_bytes());

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statement_uses_only_period_events_for_closing_balance() {
        let statement = StatementData {
            customer_name: "Contoh".into(),
            from: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            to: NaiveDate::from_ymd_opt(2026, 1, 31).unwrap(),
            opening_idr: 0,
            unknown_count: 1,
            items: vec![StatementItem {
                date: NaiveDate::from_ymd_opt(2026, 1, 10).unwrap(),
                description: "Belanja".into(),
                debit_idr: 100_000,
                credit_idr: 0,
            }],
        };
        let bytes = generate_statement_pdf(&statement);
        let pdf = String::from_utf8_lossy(&bytes);
        assert!(pdf.starts_with("%PDF-1.4"));
        assert!(pdf.contains("100.000"));
        assert!(!pdf.contains("60.000"));
        assert!(pdf.contains("1 transaksi tanpa tanggal"));
        let february = StatementData {
            from: NaiveDate::from_ymd_opt(2026, 2, 1).unwrap(),
            to: NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(),
            opening_idr: 100_000,
            items: vec![StatementItem {
                date: NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(),
                description: "Pembayaran".into(),
                debit_idr: 0,
                credit_idr: 40_000,
            }],
            ..statement
        };
        let february_pdf = generate_statement_pdf(&february);
        let february_pdf = String::from_utf8_lossy(&february_pdf);
        assert!(february_pdf.contains("100.000"));
        assert!(february_pdf.contains("40.000"));
        assert!(february_pdf.contains("60.000"));
    }

    #[test]
    fn generates_valid_pdf_structure_and_header() {
        let bill = CustomerBillData {
            customer_id: Uuid::new_v4(),
            customer_code: Some("P017".into()),
            customer_name: "DESA SUMBARANG".into(),
            customer_address: Some("Kecamatan Jatinegara".into()),
            printed_at: Utc::now(),
            items: vec![
                UnpaidBillItem {
                    effective_date: NaiveDate::from_ymd_opt(2026, 11, 25),
                    description: "Kertas F4 1 Rim".into(),
                    quantity: Some("1".into()),
                    unit_price_idr: Some(55000),
                    debit_idr: 55000,
                    allocated_idr: 0,
                    remaining_idr: 55000,
                },
                UnpaidBillItem {
                    effective_date: NaiveDate::from_ymd_opt(2026, 11, 26),
                    description: "Spidol Whiteboard".into(),
                    quantity: Some("4".into()),
                    unit_price_idr: Some(10000),
                    debit_idr: 40000,
                    allocated_idr: 10000,
                    remaining_idr: 30000,
                },
            ],
        };

        let pdf = generate_customer_bill_pdf(&bill);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        let pdf_str = String::from_utf8_lossy(&pdf);
        assert!(pdf_str.contains("/Catalog"));
        assert!(pdf_str.contains("/Pages"));
        assert!(pdf_str.contains("PIUTANG REZA PUTRA"));
        assert!(pdf_str.contains("DESA SUMBARANG"));
        assert!(pdf_str.contains("55.000"));
        assert!(pdf_str.contains("85.000")); // Total sisa tagihan 55.000 + 30.000
    }
}
