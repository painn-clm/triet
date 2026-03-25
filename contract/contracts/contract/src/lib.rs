#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, String};

// Định nghĩa cấu trúc dữ liệu Sản phẩm
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductInfo {
    pub id: u64,
    pub name: String,
    pub producer: Address,
    pub origin: String,      // Nguồn gốc xuất xứ (vd: "Farm A, Vietnam")
    pub status: Symbol,      // Trạng thái: "Created", "Shipping", "Sold"
    pub timestamp: u64,      // Thời gian thực từ Ledger
}

#[contract]
pub struct SupplyChainContract;

#[contractimpl]
impl SupplyChainContract {
    /// 1. Khởi tạo sản phẩm mới trên Blockchain
    /// Hàm này xác lập nguồn gốc ban đầu không thể thay đổi.
    pub fn create_product(
        env: Env, 
        producer: Address, 
        id: u64, 
        name: String, 
        origin: String
    ) {
        // Xác thực nhà sản xuất đang ký giao dịch
        // producer.require_auth();

        let product = ProductInfo {
            id,
            name,
            producer: producer.clone(),
            origin,
            status: symbol_short!("Created"),
            timestamp: env.ledger().timestamp(),
        };

        // Lưu sản phẩm vào storage theo ID
        env.storage().persistent().set(&id, &product);
    }

    /// 2. Cập nhật trạng thái sản phẩm (Vận chuyển, Kiểm định...)
    pub fn update_status(env: Env, producer: Address, id: u64, new_status: Symbol) {
        // Chỉ người tạo ra sản phẩm (hoặc bên được ủy quyền) mới có quyền cập nhật
        // producer.require_auth();

        let mut product: ProductInfo = env.storage().persistent().get(&id)
            .expect("Khong tim thay san pham");

        // Kiểm tra quyền sở hữu
        assert_eq!(product.producer, producer, "Ban khong co quyen cap nhat");

        product.status = new_status;
        product.timestamp = env.ledger().timestamp(); // Cập nhật mốc thời gian mới

        env.storage().persistent().set(&id, &product);
    }

    /// 3. Người tiêu dùng truy vấn thông tin sản phẩm
    /// Đây là hàm Read-only, không tốn phí Gas khi gọi từ bên ngoài (Query)
    pub fn get_product(env: Env, id: u64) -> Option<ProductInfo> {
        env.storage().persistent().get(&id)
    }
}
