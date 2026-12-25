export interface UserInfo {
  id: string;
  outlet_id: string;
  username: string;
  full_name: string;
  roles: string[];
  permissions: string[];
}

export interface ModifierOption {
  id: string;
  name: string;
  price_delta: string;
  is_available: boolean;
}

export interface ModifierGroup {
  id: string;
  name: string;
  min_select: number;
  max_select: number;
  is_required: boolean;
  options: ModifierOption[];
}

export interface Product {
  id: string;
  category_id: string;
  category_name: string;
  station_code: 'KITCHEN' | 'BAR';
  sku: string;
  name: string;
  description?: string;
  price: string;
  image_url?: string;
  is_available: boolean;
  is_active: boolean;
  modifier_groups: ModifierGroup[];
}

export interface Category {
  id: string;
  name: string;
  description?: string;
  sort_order: number;
  is_active: boolean;
}

export interface DiningArea {
  id: string;
  name: string;
  sort_order: number;
}

export interface DiningTable {
  id: string;
  area_id: string;
  area_name: string;
  table_code: string;
  capacity: number;
  status: 'AVAILABLE' | 'OCCUPIED' | 'RESERVED' | 'CLEANING' | 'OUT_OF_SERVICE';
  active_order_id?: string | null;
  order_number?: string | null;
  order_status?: string | null;
  payment_status?: string | null;
  order_total?: string | null;
}

export interface CartItem {
  localId: string;
  product: Product;
  quantity: number;
  selectedModifiers: ModifierOption[];
  notes: string;
}

export interface OrderSummary {
  id: string;
  order_number: string;
  order_type: 'DINE_IN' | 'TAKEAWAY' | 'ONLINE';
  order_channel?: string;
  external_order_ref?: string;
  status: string;
  payment_status: string;
  subtotal: string;
  discount_amount: string;
  loyalty_discount_amount: string;
  service_charge_amount: string;
  tax_amount: string;
  total_amount: string;
  notes?: string;
  table_code?: string;
  customer_name?: string;
  waiter_name: string;
  item_count: number;
  created_at: string;
  submitted_at?: string;
}

export interface OrderDetailItem {
  id: string;
  product_id: string;
  product_name: string;
  sku: string;
  station_code: string;
  unit_price: string;
  modifier_total: string;
  quantity: number;
  line_total: string;
  notes?: string;
  status: string;
  cancel_reason?: string;
  modifiers: { group: string; option: string; price_delta: string }[];
}

export interface OrderDetail {
  id: string;
  order_number: string;
  order_type: string;
  order_channel?: string;
  external_order_ref?: string;
  table_id?: string;
  table_code?: string;
  customer_id?: string;
  customer_name?: string;
  member_id?: string;
  member_code?: string;
  waiter_name: string;
  status: string;
  payment_status: string;
  subtotal: string;
  discount_amount: string;
  discount_reason?: string;
  loyalty_discount_amount: string;
  loyalty_points_redeemed: number;
  tax_rate: string;
  tax_amount: string;
  service_charge_rate: string;
  service_charge_amount: string;
  total_amount: string;
  notes?: string;
  cancel_reason?: string;
  receipt_id?: string;
  receipt_number?: string;
  created_at: string;
  items: OrderDetailItem[];
  history: { from_status?: string; to_status: string; reason?: string; actor_name?: string; created_at: string }[];
}

export interface PrepItem {
  id: string;
  ticket_id: string;
  ticket_number: string;
  order_id: string;
  order_number: string;
  order_type: string;
  order_channel?: string | null;
  external_order_ref?: string | null;
  table_code?: string;
  created_by_name?: string | null;
  station_code: 'KITCHEN' | 'BAR';
  product_name: string;
  quantity: number;
  modifiers_text?: string;
  notes?: string;
  status: 'QUEUED' | 'ACCEPTED' | 'PREPARING' | 'READY' | 'SERVED' | 'CANCELLED';
  issue_flag?: string;
  started_at?: string;
  ready_at?: string;
  created_at: string;
}

export interface PaymentRecord {
  id: string;
  order_id: string;
  order_number: string;
  payment_ref: string;
  method: string;
  provider: string;
  provider_mode: string;
  provider_ref?: string;
  amount: string;
  tendered_amount?: string;
  change_amount?: string;
  status: string;
  refunded_amount: string;
  failure_reason?: string;
  cashier_name: string;
  receipt_id?: string;
  receipt_number?: string;
  verified_at?: string;
  created_at: string;
}

export interface ReceiptRecord {
  id: string;
  order_id: string;
  payment_id: string;
  receipt_number: string;
  reprint_count: number;
  issued_at: string;
  snapshot: {
    receipt_number: string;
    order_number: string;
    order_type?: string;
    order_channel?: string | null;
    external_order_ref?: string | null;
    cashier_name?: string | null;
    payment_ref: string;
    outlet_name: string;
    outlet_address?: string;
    outlet_phone?: string;
    footer?: string;
    issued_at: string;
    payment_method: string;
    provider_mode: string;
    items: {
      name: string;
      quantity: number;
      unit_price: string;
      modifier_total: string;
      line_total: string;
      modifiers: string[];
      notes?: string;
    }[];
    subtotal: string;
    discount_amount: string;
    loyalty_discount_amount: string;
    service_charge_amount: string;
    tax_amount: string;
    total_amount: string;
    tendered_amount?: string;
    change_amount?: string;
  };
}

export interface OutletSettings {
  outlet_id: string;
  outlet_name: string;
  outlet_address?: string;
  outlet_phone?: string;
  timezone: string;
  currency: string;
  business_day_cutoff: string;
  tax_enabled: boolean;
  tax_rate: string;
  service_charge_enabled: boolean;
  service_charge_rate: string;
  stock_deduction_trigger: 'PAYMENT_SUCCEEDED' | 'ORDER_SUBMITTED';
  negative_stock_policy: 'WARN' | 'BLOCK' | 'ALLOW';
  loyalty_earn_amount_per_point: string;
  loyalty_redeem_value_per_point: string;
  receipt_footer?: string;
  payment_provider_mode: string;
  shift_variance_approval_threshold: string;
}

export interface CustomerRecord {
  id: string;
  display_name: string;
  phone?: string;
  email?: string;
  notes?: string;
  member_id?: string;
  member_code?: string;
  tier?: string;
  points_balance: number;
}

export interface IngredientRecord {
  id: string;
  sku: string;
  name: string;
  unit_code: string;
  quantity: string;
  min_stock: string;
  cost_per_unit: string;
  valuation: string;
  is_low: boolean;
}

export interface ShiftRecord {
  id: string;
  shift_number: string;
  cashier_id: string;
  cashier_name: string;
  status: 'OPEN' | 'CLOSED' | 'PENDING_APPROVAL';
  opening_float: string;
  expected_cash?: string;
  counted_cash?: string;
  variance?: string;
  variance_reason?: string;
  approver_name?: string;
  opened_at: string;
  closed_at?: string;
}

export interface SmtpSettings {
  outlet_id: string;
  enabled: boolean;
  host: string;
  port: number;
  tls_mode: 'STARTTLS' | 'TLS' | 'NONE';
  username: string;
  has_password: boolean;
  from_email: string;
  from_name: string;
  updated_at?: string | null;
  env_configured: boolean;
  effective_source: 'DATABASE' | 'ENV' | 'NONE';
}
