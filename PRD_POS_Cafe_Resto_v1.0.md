# PRODUCT REQUIREMENTS DOCUMENT (PRD)
# POS CAFE & RESTO MANAGEMENT SYSTEM

| Metadata | Value |
|---|---|
| Document | Product Requirements Document |
| Product | POS Cafe & Resto Management System |
| Version | 1.0.0 |
| Status | Draft — for repository audit and stakeholder validation |
| Date | 20 December 2026 |
| Primary language | Bahasa Indonesia |
| Architecture approach | Modular application; Atomic Design for frontend UI |
| Proposed frontend | React + TypeScript |
| Proposed backend | Rust + Axum (subject to repository audit) |
| Proposed database | PostgreSQL (subject to repository audit) |
| Reference | User-provided video: “Cara Kerja POS Cafe & Resto” |

> **Document status and evidence policy:** This PRD describes the intended product and its requirements. It does not assert that any feature, API, database table, folder, or technology already exists. Existing implementation must be confirmed through repository inspection. Every item should be classified as `EXISTING`, `PARTIAL`, `MISSING`, `PLANNED`, or `NOT VERIFIED` during the audit.

---

## Document Control

### Revision History

| Version | Date | Change |
|---|---|---|
| 1.0.0 | 2026-12-20 | Initial structured PRD based on the POS workflow reference and current discussion |

### Approval

| Role | Responsibility | Status |
|---|---|---|
| Product Owner | Validates business scope and priorities | Pending |
| Operations Manager | Validates store procedures | Pending |
| Finance / Owner | Validates payment and reporting rules | Pending |
| Technical Lead | Validates architecture and feasibility | Pending |
| QA Lead | Validates acceptance and test strategy | Pending |

---

# 1. Executive Summary

POS Cafe & Resto is an integrated operational system for managing restaurant and cafe activities from customer ordering through preparation, payment, inventory movement, receipts, membership, and business reporting.

The central coordination capability is the **POS Hub**. POS Hub receives and coordinates operational transactions and communicates with the Order, Payment, Inventory, Kitchen, Bar, Receipt, Membership, and Reporting capabilities.

The reference video illustrates these main actors and components:

- Pelanggan (Customer)
- Pelayan (Waiter)
- Kasir (Cashier)
- POS Hub
- Order
- Pembayaran
- Inventori
- Laporan
- Dapur (Kitchen)
- Bar
- Struk (Receipt)
- Member
- Stok bahan (Ingredient stock)
- Dashboard

The product must provide a traceable transaction lifecycle. An order's preparation status must be independent from its payment status. Kitchen and Bar must receive only the items routed to their respective preparation stations. Inventory changes must be recorded as auditable stock movements and must not be duplicated when events are retried.

## 1.1 Product Vision

Provide one reliable operational platform that helps cafe and restaurant teams serve customers accurately, process transactions safely, control ingredient usage, and understand business performance using consistent operational data.

## 1.2 Product Goals

1. Reduce order entry and handoff errors.
2. Provide a shared and current view of order status.
3. Separate kitchen and bar preparation queues.
4. Ensure payment records are traceable and reconcilable.
5. Track ingredient stock through recipe-based usage and manual stock movements.
6. Provide trustworthy shift, sales, product, and inventory reports.
7. Enforce role-based access and auditable sensitive actions.
8. Support desktop, tablet, and mobile-sized interfaces where the workflow is appropriate.
9. Keep frontend components reusable through Atomic Design.
10. Preserve existing repository architecture and business logic during implementation.

## 1.3 Success Metrics

Targets must be agreed after baseline measurement. Suggested measurable indicators:

| Metric | Measurement |
|---|---|
| Order accuracy | Correct items and modifiers / total submitted order items |
| Order handoff latency | Time from order submission to station receipt |
| Payment reconciliation | Difference between recorded and verified settlement |
| Inventory variance | Difference between theoretical and physical stock |
| Duplicate transaction rate | Duplicate financial or stock effects per transaction |
| System availability | Available service time / scheduled operating time |
| Report consistency | Report totals matching source transaction ledger |
| Task completion | Successful completion of defined user workflows |

Do not insert arbitrary numeric targets before the business owner confirms baseline and service expectations.

---

# 2. Scope

## 2.1 In Scope

- Authentication and user sessions
- Role and permission management
- Customer records
- Employee and shift context
- Table and dining area management
- Menu, category, product, modifier, and pricing management
- Order entry and order lifecycle
- POS Hub orchestration
- Kitchen Display System (KDS)
- Bar Display System (BDS)
- Payment recording and payment provider integration boundary
- Cashier shift and cash reconciliation
- Receipt generation and reprint audit
- Ingredient, recipe, supplier, and inventory management
- Membership and loyalty points
- Operational dashboard
- Sales, payment, cashier, product, and inventory reporting
- Audit log
- Notifications and real-time updates
- Backup, monitoring, and operational administration

## 2.2 Out of Scope for Initial Release

Unless explicitly approved and supported by the existing system:

- Full accounting/general ledger
- Payroll and HR administration
- Tax filing automation
- Marketplace and third-party delivery marketplace integration
- Customer-facing native mobile applications
- Multi-country tax and currency support
- Automated purchasing and supplier payment
- AI demand forecasting
- Offline-first multi-device conflict resolution
- Franchise royalty management

These may be future capabilities and must not be represented as available in the first release.

## 2.3 Assumptions Requiring Confirmation

- The initial deployment may serve one business location, with a data model that does not prevent future multi-outlet support.
- QRIS, card, and cash are desired payment methods, but the payment provider and integration contract are not yet confirmed.
- Kitchen and Bar are separate preparation stations.
- Menu products may use recipes to calculate ingredient consumption.
- The video is a workflow reference, not a complete technical specification.
- Currency, tax, service charge, rounding, receipt legal requirements, and local fiscal rules require business confirmation.

---

# 3. Stakeholders and User Personas

| Persona | Main responsibility | Primary system access |
|---|---|---|
| Owner | Business oversight and financial review | Dashboard, reports, configuration |
| Super Admin | Technical and tenant-wide administration | User, role, configuration, audit |
| Manager | Daily operations and approvals | Orders, shifts, menu, inventory, reports |
| Cashier | Payment and shift handling | POS checkout, payment, receipt, shift |
| Waiter | Customer and table ordering | Table, menu, order creation |
| Kitchen Staff | Food preparation | Kitchen queue and item status |
| Bar Staff | Beverage preparation | Bar queue and item status |
| Inventory Staff | Stock and purchasing records | Ingredients, stock movements, suppliers |
| Customer | Receives service and optionally joins membership | Customer-facing receipt / membership functions |

## 3.1 Permission Principles

- Apply least privilege.
- Deny access by default.
- Validate permissions on the backend, not only by hiding UI controls.
- Sensitive actions require explicit permission and audit records.
- A user must not approve their own action when a separation-of-duties rule is configured.
- Role names are not sufficient; permissions must be defined at action and resource level.

---

# 4. Product Navigation and Information Architecture

The final navigation must be reconciled with the repository's existing menu and route definitions.

Suggested navigation groups:

1. Overview
   - Dashboard
2. Front of House
   - POS / Orders
   - Tables
   - Customers
3. Preparation
   - Kitchen Display
   - Bar Display
4. Catalog
   - Categories
   - Menu Products
   - Modifiers
   - Recipes
5. Finance
   - Payments
   - Cashier Shifts
   - Receipts
6. Inventory
   - Ingredients
   - Stock Overview
   - Stock Movements
   - Stock Opname
   - Suppliers
7. Loyalty
   - Members
   - Points Ledger
8. Reports
   - Sales
   - Products
   - Payments
   - Cashier / Shift
   - Inventory
9. Administration
   - Users
   - Roles and Permissions
   - Outlet / Store Settings
   - Audit Log
   - System Settings

Navigation visibility must be permission-aware. Direct URL and API access must still be authorized server-side.

---

# 5. System Architecture Requirements

## 5.1 Logical Architecture

```text
[Waiter UI] [Cashier UI] [Kitchen UI] [Bar UI] [Management UI]
                         |
                  React + TypeScript
                 Atomic Design Components
                         |
                 API Client / Auth Layer
                         |
                  Backend API Boundary
                         |
              POS Hub / Application Services
                         |
     +----------+---------+---------+----------+
     |          |         |         |          |
   Orders    Payments  Inventory  Kitchen     Bar
     |          |         |         |          |
     +----------+---------+---------+----------+
                         |
                  PostgreSQL Database
                         |
            Reporting / Audit / Integration
```

This is a logical target architecture, not a claim about the current repository or deployment topology.

## 5.2 Architectural Principles

- Modular boundaries: each domain owns its business rules.
- Single source of truth: transaction facts are stored once and referenced by stable identifiers.
- Backend authority: price, discount, tax, permission, payment state, and stock effects are validated server-side.
- Transaction integrity: related database changes must commit atomically where appropriate.
- Idempotency: retries must not create duplicate orders, payments, points, or stock movements.
- Traceability: important state transitions record actor, timestamp, reason, and source.
- Observability: logs, metrics, and traces must support incident diagnosis without exposing secrets.
- Incremental adoption: preserve the current framework, routes, schemas, and working flows unless a migration is approved.

## 5.3 Proposed Technology Direction

| Layer | Preferred direction | Decision |
|---|---|---|
| Frontend | React + TypeScript + Vite | Proposed; audit current stack first |
| UI styling | Existing styling system; Tailwind CSS if already selected | Do not add duplicate styling systems |
| Component architecture | Atomic Design | Apply to UI component composition |
| State management | Existing store; otherwise Zustand or Redux Toolkit based on complexity | Confirm after audit |
| Backend | Rust + Axum + Tokio | Optional target, not mandatory migration |
| Database access | SQLx if Rust backend is selected | Confirm database and migration approach |
| Database | PostgreSQL | Proposed; preserve existing database if different |
| Real-time | Existing WebSocket/SSE mechanism | Select based on repository |
| Cache / queue | Redis or message broker only where justified | Not mandatory for MVP |
| Deployment | Existing Docker / deployment approach | Preserve service names and configuration |

**Language recommendation:** Prefer TypeScript for frontend. For backend, use the language already established in a working codebase unless there is a documented reason to introduce Rust. Rust is a strong option for a new backend or isolated performance-critical service, but migrating a working backend only for performance or fashion is not justified without profiling and a migration plan.

---

# 6. Frontend Architecture — Atomic Design

Atomic Design applies to UI components. It does not require backend services, repositories, database tables, or domain modules to be named atoms/molecules/organisms.

## 6.1 Atoms

Smallest reusable UI elements. Examples:

- Button
- TextInput
- NumberInput
- Checkbox
- Radio
- Switch
- Select
- Label
- Badge
- StatusDot
- Icon
- Avatar
- Spinner
- Skeleton
- Tooltip
- Divider
- CurrencyText
- QuantityStepper

Requirements:
- Single visual responsibility.
- Typed props and predictable variants.
- Accessible keyboard and screen-reader behavior.
- No direct database access.
- No domain-specific transaction side effects.
- Styling follows shared design tokens.

## 6.2 Molecules

Small functional combinations of atoms. Examples:

- FormField
- SearchField
- DateRangePicker
- ProductTile
- MenuItemRow
- OrderLineItem
- TableStatusCard
- PaymentMethodSelector
- CustomerSummary
- StockLevelIndicator
- PriceBreakdown
- ConfirmationDialog
- UserMenu
- NotificationItem

Requirements:
- Compose atoms rather than reimplementing them.
- Own small interaction behavior only.
- Receive data and callbacks through typed interfaces.
- Avoid duplicating similar molecules across modules.

## 6.3 Organisms

Large interface sections that implement a meaningful UI region. Examples:

- POSProductCatalog
- POSCartPanel
- POSCheckoutPanel
- TableMap
- KitchenOrderBoard
- BarOrderBoard
- InventoryMovementTable
- CustomerDirectory
- CashierShiftPanel
- SalesSummaryPanel
- ReportFilterPanel
- ApplicationSidebar
- ApplicationHeader

Requirements:
- Compose molecules and atoms.
- Keep domain orchestration in hooks/services rather than giant components.
- Define loading, empty, error, and permission-denied states.
- Support responsive layouts where appropriate.

## 6.4 Templates

Reusable page layouts and composition structures. Examples:

- DashboardTemplate
- POSWorkspaceTemplate
- KitchenDisplayTemplate
- BarDisplayTemplate
- ManagementListTemplate
- ReportTemplate
- AuthenticationTemplate

Templates define layout regions, navigation placement, responsive behavior, and page composition. They should not own authoritative business rules.

## 6.5 Pages

Route-level screens, for example:

- DashboardPage
- POSPage
- OrdersPage
- OrderDetailPage
- TablesPage
- KitchenPage
- BarPage
- PaymentsPage
- InventoryPage
- RecipesPage
- MembersPage
- ReportsPage
- SettingsPage

Pages connect route parameters, permission state, data loading, and templates.

## 6.6 Component Quality Rules

- Reuse before create.
- One source of truth for shared UI primitives.
- Avoid circular imports.
- Use consistent naming and export conventions.
- Do not put all application logic into `pages/`.
- Do not create an abstraction for a single trivial use unless it improves clarity.
- Test components at the appropriate level.
- Document component variants and accessibility behavior.

## 6.7 Repository Compatibility Rule

The folder names above are a target vocabulary, not permission to restructure the repository. First inspect the actual folders. If existing folders use different names or a feature-based structure, document the mapping and retain it unless an approved migration is issued.

---

# 7. Functional Requirements by System

Each requirement has a stable ID and a priority:
- `P0`: required for safe core operation / MVP.
- `P1`: important for initial business completeness.
- `P2`: enhancement or later phase.

## 7.1 Authentication, Users, Roles, and Permissions

### Purpose
Control who can access the system and which operations they may perform.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-AUTH-001 | User can sign in using configured credentials and receive a secure session. | P0 |
| FR-AUTH-002 | User can sign out and invalidate the active session. | P0 |
| FR-AUTH-003 | System enforces session expiry and configurable idle timeout. | P0 |
| FR-AUTH-004 | Administrator can create, edit, deactivate, and reactivate users. | P0 |
| FR-AUTH-005 | Administrator can assign one or more approved roles to a user. | P0 |
| FR-AUTH-006 | Administrator can manage permissions by action and resource. | P0 |
| FR-AUTH-007 | Backend rejects unauthorized requests even when the UI is bypassed. | P0 |
| FR-AUTH-008 | Password reset follows a verified and time-limited process. | P1 |
| FR-AUTH-009 | Sensitive user and permission changes are recorded in audit logs. | P0 |
| FR-AUTH-010 | System supports optional stronger authentication for privileged users. | P2 |

### Business Rules
- Deactivated users cannot start new sessions.
- User deletion should normally be soft deletion/deactivation to preserve transaction history.
- Historical transactions retain the user identity snapshot or immutable reference needed for audit.
- Role changes take effect according to a documented session refresh policy.

### Acceptance Criteria
- A user without `payment.refund` cannot refund through UI or direct API.
- A deactivated user cannot authenticate.
- Role changes and sensitive actions produce audit entries.

---

## 7.2 Customer Management

### Purpose
Maintain customer identity and optional order history / loyalty association.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-CUST-001 | Authorized staff can create a customer profile. | P1 |
| FR-CUST-002 | Staff can search customers by configured identifiers. | P1 |
| FR-CUST-003 | Staff can view and update permitted customer details. | P1 |
| FR-CUST-004 | System can associate an order with a customer or mark it walk-in/anonymous. | P0 |
| FR-CUST-005 | Staff can view customer order history according to permission. | P1 |
| FR-CUST-006 | System validates duplicate customer identifiers according to business policy. | P1 |
| FR-CUST-007 | Customer data can be deactivated or anonymized under approved retention policy. | P2 |

### Data
Customer ID, display name, phone/email where collected, consent flags, created/updated timestamps, status, and optional notes.

### Business Rules
- Collect only information needed for service and approved loyalty functions.
- Do not expose customer personal data to roles that do not need it.
- Customer association must not be required for a normal walk-in sale unless business policy says otherwise.

### Acceptance Criteria
- A cashier can attach a customer to an eligible order.
- Search results respect access controls.
- Customer changes are auditable where required.

---

## 7.3 Employee, Waiter, and Shift Context

### Purpose
Identify the staff member responsible for operational actions and support shift accountability.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-STAFF-001 | System stores staff profile and employment status. | P1 |
| FR-STAFF-002 | Waiter can view available tables and their assigned tables. | P0 |
| FR-STAFF-003 | Order records capture the creating waiter and relevant actor history. | P0 |
| FR-STAFF-004 | Manager can assign or change table responsibility. | P1 |
| FR-STAFF-005 | Cashier can open and close a cashier shift when permitted. | P0 |
| FR-STAFF-006 | Shift records opening float, cash movements, expected cash, counted cash, and variance. | P1 |

### Business Rules
- Staff profile and login account are related but distinct concepts.
- Shift close must not silently alter transaction totals.
- Variances require reason and audit record.

---

## 7.4 Table and Dining Area Management

### Purpose
Represent the restaurant's physical seating and occupancy state.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-TABLE-001 | Manager can create and configure dining areas and tables. | P1 |
| FR-TABLE-002 | Waiter can see table status and active order summary. | P0 |
| FR-TABLE-003 | System can associate a dine-in order with a table. | P0 |
| FR-TABLE-004 | Authorized staff can transfer or merge table orders. | P1 |
| FR-TABLE-005 | System prevents conflicting active occupancy assignments. | P0 |
| FR-TABLE-006 | Table can be marked unavailable for maintenance. | P1 |

### Suggested Table States
`AVAILABLE`, `OCCUPIED`, `RESERVED`, `CLEANING`, `OUT_OF_SERVICE`.

Table state must be derived or updated through validated operations, not by arbitrary client-side toggles.

### Acceptance Criteria
- A table cannot receive two conflicting active dine-in sessions unless split/merge policy explicitly allows it.
- Moving an order preserves order and item history.

---

## 7.5 Menu, Product, Category, and Modifier Management

### Purpose
Maintain sellable products, availability, pricing, and selectable options.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-MENU-001 | Authorized manager can create and maintain menu categories. | P0 |
| FR-MENU-002 | Authorized manager can create and maintain products. | P0 |
| FR-MENU-003 | Product supports name, description, image reference, SKU/code, price, and status as configured. | P0 |
| FR-MENU-004 | Product can be assigned to a preparation station such as Kitchen or Bar. | P0 |
| FR-MENU-005 | Product can have modifier groups and options. | P1 |
| FR-MENU-006 | System supports scheduled availability if required. | P2 |
| FR-MENU-007 | System can mark a product unavailable without deleting historical sales. | P0 |
| FR-MENU-008 | Price changes preserve the price snapshot on existing order items. | P0 |
| FR-MENU-009 | Manager can configure tax and service-charge behavior after policy confirmation. | P1 |

### Business Rules
- Product price is validated on the server.
- Existing order item totals do not change when catalog price changes.
- A product routed to Kitchen or Bar must have a valid station configuration.
- Historical product references must remain reportable after product deactivation.

---

## 7.6 Order Management and POS Ordering

### Purpose
Create, validate, submit, modify, and track customer orders.

### Order Types
- Dine-in
- Takeaway
- Delivery only if the business enables it

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-ORDER-001 | Waiter/cashier with permission can create an order. | P0 |
| FR-ORDER-002 | Order supports order type and optional table/customer association. | P0 |
| FR-ORDER-003 | User can add products, quantity, modifiers, and item notes. | P0 |
| FR-ORDER-004 | System calculates line totals and order totals on the backend. | P0 |
| FR-ORDER-005 | User can save a draft order before submission. | P1 |
| FR-ORDER-006 | User can submit an order to POS Hub. | P0 |
| FR-ORDER-007 | System splits order items by configured preparation station. | P0 |
| FR-ORDER-008 | Authorized user can add items to an existing active order. | P1 |
| FR-ORDER-009 | Authorized user can cancel an order or item with reason. | P0 |
| FR-ORDER-010 | System records item-level and order-level status history. | P0 |
| FR-ORDER-011 | System prevents duplicate submission on network retry. | P0 |
| FR-ORDER-012 | User can view order history and detail subject to permission. | P1 |
| FR-ORDER-013 | System supports split bill or partial settlement only if approved. | P2 |

### Suggested Order Status
`DRAFT` → `SUBMITTED` → `CONFIRMED` → `IN_PREPARATION` → `READY` → `SERVED` → `COMPLETED`

Alternative terminal states:
`CANCELLED`, `REJECTED`.

Status transitions must be validated. Not every transition is legal from every state.

### Separate Payment Status
`UNPAID`, `PARTIALLY_PAID`, `PAID`, `REFUND_PENDING`, `PARTIALLY_REFUNDED`, `REFUNDED`, `PAYMENT_FAILED`.

### Business Rules
- Order status and payment status are separate state machines.
- Submitted order item price and tax/discount basis are snapshotted.
- Cancellation after preparation starts may require manager approval and reason.
- A retry must not create a second order.
- Item routing is based on product/station configuration at submission time or an explicitly versioned routing rule.

### Acceptance Criteria
- One submitted order produces one durable order record.
- Kitchen and Bar receive the correct subsets of items.
- Status changes are visible to permitted users in a timely manner.
- Cancelled items remain in audit/history and are not silently erased.

---

## 7.7 POS Hub — Transaction Orchestration

### Purpose
Coordinate domain workflows and ensure consistent handoff between ordering, preparation, payment, inventory, receipts, and reporting.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-HUB-001 | POS Hub accepts validated order commands from authorized clients. | P0 |
| FR-HUB-002 | POS Hub assigns or validates stable transaction identifiers. | P0 |
| FR-HUB-003 | POS Hub routes order items to configured preparation stations. | P0 |
| FR-HUB-004 | POS Hub publishes or dispatches domain events after committed changes. | P1 |
| FR-HUB-005 | POS Hub handles retries idempotently. | P0 |
| FR-HUB-006 | POS Hub records workflow failures and exposes recoverable status. | P0 |
| FR-HUB-007 | POS Hub coordinates receipt and reporting updates after relevant transaction events. | P1 |
| FR-HUB-008 | POS Hub does not mark payment successful without verified payment evidence. | P0 |

### Core Identifiers
- `order_id`
- `order_item_id`
- `transaction_id`
- `payment_id`
- `customer_id` (nullable for walk-in)
- `table_id` (nullable for non-dine-in)
- `created_by`
- `outlet_id` if multi-outlet is supported

### Reliability Rules
- Use database transactions for related writes.
- Use idempotency keys for client commands and payment callbacks.
- If asynchronous events are used, consider a transactional outbox/inbox pattern.
- Consumer processing must be safe under at-least-once delivery.
- Failed downstream delivery must be observable and retryable.
- Do not claim exactly-once delivery from a message broker; enforce exactly-once business effects through idempotency and constraints.

---

## 7.8 Kitchen Display System (KDS)

### Purpose
Show food items that require kitchen preparation and allow kitchen staff to manage their queue.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-KDS-001 | Kitchen screen receives only items routed to Kitchen. | P0 |
| FR-KDS-002 | Kitchen staff can view order number, table/type, item, quantity, notes, and elapsed time. | P0 |
| FR-KDS-003 | Kitchen staff can accept/start preparation. | P0 |
| FR-KDS-004 | Kitchen staff can mark an item ready. | P0 |
| FR-KDS-005 | Kitchen can view new, in-progress, ready, and cancelled items. | P0 |
| FR-KDS-006 | New orders and status changes appear through configured real-time channel or safe refresh. | P1 |
| FR-KDS-007 | Kitchen staff can flag unavailable ingredients or an operational issue. | P1 |
| FR-KDS-008 | System records actor and timestamp for preparation transitions. | P0 |

### Suggested Item States
`QUEUED`, `ACCEPTED`, `PREPARING`, `READY`, `SERVED`, `CANCELLED`.

### Rules
- Kitchen cannot alter payment state.
- Kitchen cannot edit product price.
- Cancelled items must be visibly distinguished.
- A ready event must not cause duplicate stock deduction.

---

## 7.9 Bar Display System (BDS)

### Purpose
Manage beverage preparation independently from kitchen food preparation.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-BAR-001 | Bar screen receives only items routed to Bar. | P0 |
| FR-BAR-002 | Bar staff can view order reference, item, quantity, modifiers, and notes. | P0 |
| FR-BAR-003 | Bar staff can accept and start beverage preparation. | P0 |
| FR-BAR-004 | Bar staff can mark beverage items ready. | P0 |
| FR-BAR-005 | Bar queue supports filtering by status and age. | P1 |
| FR-BAR-006 | Bar status updates are visible to waiter and POS views. | P1 |
| FR-BAR-007 | Bar staff can report unavailable ingredients or preparation issues. | P1 |

### Rules
- Bar cannot change order totals or payment state.
- Bar item lifecycle is tracked at item level.
- A mixed food-and-beverage order may be ready in parts; overall order readiness must reflect all required items.

---

## 7.10 Payment Management

### Purpose
Record, verify, reconcile, and audit customer payments.

### Payment Methods
- Cash
- QRIS through an approved provider
- Debit card through an approved provider/terminal
- Credit card through an approved provider/terminal
- Other methods only when configured

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-PAY-001 | Cashier can view amount due for an order. | P0 |
| FR-PAY-002 | Cashier can record cash tender and calculate change. | P0 |
| FR-PAY-003 | System can initiate supported electronic payment through a configured provider. | P1 |
| FR-PAY-004 | System verifies provider result using trusted server-side evidence. | P0 |
| FR-PAY-005 | System records payment reference, amount, method, status, and timestamps. | P0 |
| FR-PAY-006 | Duplicate payment callback/request does not create duplicate settlement. | P0 |
| FR-PAY-007 | Authorized user can initiate refund with reason and reference to original payment. | P1 |
| FR-PAY-008 | System supports reconciliation of provider settlement and internal records. | P1 |
| FR-PAY-009 | System supports split tender only if enabled by business policy. | P2 |
| FR-PAY-010 | Payment failures remain visible and do not mark the order paid. | P0 |

### Payment States
`INITIATED`, `PENDING`, `SUCCEEDED`, `FAILED`, `CANCELLED`, `REFUND_PENDING`, `PARTIALLY_REFUNDED`, `REFUNDED`.

### Business Rules
- Never trust a client-side success message as proof of payment.
- Electronic payment success requires verified provider response/webhook or approved terminal confirmation.
- Store only payment tokens/references permitted by the provider; do not store raw card data.
- Refunds must reference the original payment and be permission-controlled.
- Amount due is calculated from authoritative order totals and valid adjustments.
- Payment record and order payment summary must remain consistent.

### Acceptance Criteria
- Cash payment computes correct change.
- Failed QRIS/card attempt leaves the order unpaid.
- Duplicate webhook does not duplicate payment.
- Refund is auditable and cannot exceed refundable amount.

---

## 7.11 Cashier Shift and Cash Reconciliation

### Purpose
Track cashier accountability across a working shift.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-SHIFT-001 | Cashier can open a shift with opening cash float. | P0 |
| FR-SHIFT-002 | System associates eligible cash transactions with the active shift. | P0 |
| FR-SHIFT-003 | System records cash-in/cash-out with reason and permission. | P1 |
| FR-SHIFT-004 | Cashier can enter counted cash at shift close. | P0 |
| FR-SHIFT-005 | System calculates expected cash and variance. | P0 |
| FR-SHIFT-006 | Manager can review and approve shift variance where required. | P1 |
| FR-SHIFT-007 | Closed shift cannot be silently edited. | P0 |

### Reconciliation Formula
Expected cash must be defined by business policy, typically:

`opening_float + cash_sales + cash_in - cash_out - cash_refunds`

The exact treatment of tips, paid-outs, drawer transfers, and corrections must be confirmed.

---

## 7.12 Receipt Management

### Purpose
Produce customer receipts and maintain receipt history.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-REC-001 | System generates receipt after qualifying payment/settlement event. | P0 |
| FR-REC-002 | Receipt shows business identity, receipt number, date/time, items, quantities, prices, discounts, taxes/charges, payment method, and totals as applicable. | P0 |
| FR-REC-003 | Authorized cashier can reprint or resend a receipt. | P1 |
| FR-REC-004 | Reprint action is logged. | P1 |
| FR-REC-005 | Receipt can be rendered for supported printer sizes and digital format. | P1 |
| FR-REC-006 | Receipt number is unique within its defined scope. | P0 |

### Rules
- A reprint must not create a new payment or sale.
- Receipt content should use transaction snapshots.
- Receipt void/correction behavior must follow approved fiscal and legal requirements.

---

## 7.13 Inventory and Ingredient Management

### Purpose
Track raw materials, stock balance, stock movement, and stock availability.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-INV-001 | Inventory staff can register ingredients and units of measure. | P0 |
| FR-INV-002 | System records stock receipt/inbound movement. | P0 |
| FR-INV-003 | System records stock issue/outbound movement with reason. | P0 |
| FR-INV-004 | System calculates stock balance from controlled movements or a reconciled balance model. | P0 |
| FR-INV-005 | Manager can configure minimum stock thresholds. | P1 |
| FR-INV-006 | System alerts when stock reaches configured threshold. | P1 |
| FR-INV-007 | System supports stock opname and adjustment with reason. | P1 |
| FR-INV-008 | System records supplier and purchase reference where applicable. | P1 |
| FR-INV-009 | Inventory movement is traceable to source transaction where applicable. | P0 |
| FR-INV-010 | System prevents duplicate stock movement for the same business event. | P0 |
| FR-INV-011 | Staff can view movement history and stock valuation if valuation policy is configured. | P1 |

### Stock Movement Types
`PURCHASE_IN`, `SALE_CONSUMPTION`, `WASTE`, `TRANSFER_IN`, `TRANSFER_OUT`, `ADJUSTMENT_IN`, `ADJUSTMENT_OUT`, `RETURN`.

### Rules
- Every adjustment requires actor, timestamp, reason, and reference.
- Do not silently overwrite stock balance.
- Use decimal precision appropriate to each unit.
- Define whether negative stock is blocked, warned, or allowed with approval.
- Inventory effects must be idempotent.
- A cancelled order must reverse stock only if stock consumption was previously posted and policy requires reversal.

---

## 7.14 Recipe and Menu Costing

### Purpose
Define ingredient consumption for each sellable product and support theoretical stock deduction.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-RECIPE-001 | Authorized user can create a recipe for a menu product. | P1 |
| FR-RECIPE-002 | Recipe contains ingredient, quantity, and unit. | P1 |
| FR-RECIPE-003 | System validates compatible unit conversion. | P1 |
| FR-RECIPE-004 | Recipe can be versioned/effective-dated so historical transactions retain the applicable recipe basis. | P1 |
| FR-RECIPE-005 | System calculates theoretical ingredient consumption from eligible sold quantities. | P1 |
| FR-RECIPE-006 | System can estimate recipe cost from configured ingredient cost. | P2 |
| FR-RECIPE-007 | Authorized user can configure modifiers/add-ons that affect ingredient usage. | P2 |

### Business Rules
- Recipe quantity must be positive and unit-compatible.
- Recipe edits must not retroactively rewrite prior stock movements.
- Define the posting trigger for consumption: order submission, preparation start, item served, or paid/closed. This is a business decision and must be consistent.
- Use a unique source reference such as order item + recipe version + posting event to prevent duplicate deductions.
- Waste and staff meals must be represented as separate movement reasons where tracked.

---

## 7.15 Supplier and Purchasing Records

### Purpose
Record supplier information and inbound stock evidence.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-SUP-001 | Inventory staff can maintain supplier records. | P1 |
| FR-SUP-002 | Staff can record purchase/inbound references and received quantities. | P1 |
| FR-SUP-003 | Partial receipt can be recorded if purchasing workflow is enabled. | P2 |
| FR-SUP-004 | Supplier-linked stock receipt creates auditable inventory movements. | P1 |

This module is not a full procurement or accounts-payable system unless separately scoped.

---

## 7.16 Membership and Loyalty

### Purpose
Support customer membership and configurable reward points.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-MEM-001 | Authorized staff can register a member. | P1 |
| FR-MEM-002 | System assigns a unique member identifier. | P1 |
| FR-MEM-003 | Staff can identify a member during an eligible order. | P1 |
| FR-MEM-004 | System calculates points using a configurable earning rule. | P1 |
| FR-MEM-005 | Authorized staff can redeem points according to configured rules. | P1 |
| FR-MEM-006 | System maintains an immutable points ledger. | P0 |
| FR-MEM-007 | System prevents duplicate point earning for the same qualifying transaction. | P0 |
| FR-MEM-008 | Refund/cancellation can reverse points according to policy. | P1 |
| FR-MEM-009 | System supports membership tiers if enabled. | P2 |

### Rules
- Points are not a mutable number without ledger evidence.
- Earning and redemption must be idempotent.
- Redemption must validate balance and eligibility server-side.
- Expiry, conversion rate, and tier thresholds require business confirmation.

---

## 7.17 Dashboard and Reporting

### Purpose
Provide operational visibility and trustworthy business summaries.

### Functional Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-REP-001 | Dashboard shows sales and transaction summaries for selected period. | P0 |
| FR-REP-002 | Dashboard shows active orders and preparation status. | P1 |
| FR-REP-003 | Dashboard shows payment method breakdown. | P1 |
| FR-REP-004 | Dashboard shows best-selling products by defined metric. | P1 |
| FR-REP-005 | Dashboard shows low-stock alerts. | P1 |
| FR-REP-006 | Authorized users can filter reports by date, shift, cashier, product, and outlet where applicable. | P1 |
| FR-REP-007 | Reports reconcile to underlying transactions and payment records. | P0 |
| FR-REP-008 | Reports can be exported in approved formats. | P2 |
| FR-REP-009 | Voids, discounts, refunds, and adjustments are separately identifiable. | P0 |

### Report Catalogue
- Daily/weekly/monthly sales
- Transaction detail
- Sales by product/category
- Payment method summary
- Refund and void report
- Discount report
- Cashier shift report
- Cash variance report
- Kitchen/bar preparation performance
- Inventory balance and movement
- Stock opname variance
- Recipe theoretical consumption
- Member and points activity

### Reporting Rules
- Define whether sales figures are gross, net, before tax, after tax, or after discount.
- Exclude failed payments from settled sales.
- Do not count a refund as a new sale.
- Use consistent timezone and business-day cutoff.
- Report queries must not expose data beyond the user's outlet and permission scope.

---

## 7.18 Notifications and Real-Time Updates

### Purpose
Keep relevant screens informed of operational events.

### Events
- Order submitted
- Kitchen item queued / started / ready
- Bar item queued / started / ready
- Order ready
- Payment succeeded / failed
- Stock threshold reached
- Shift opened / closed
- Integration failure requiring attention

### Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-RT-001 | Authorized clients receive relevant updates through configured real-time mechanism. | P1 |
| FR-RT-002 | Reconnecting clients can recover current state from authoritative API. | P0 |
| FR-RT-003 | Events include stable IDs and version/timestamp metadata. | P1 |
| FR-RT-004 | Client handles duplicate and out-of-order events safely. | P0 |
| FR-RT-005 | Sensitive event payloads are permission-filtered. | P0 |

Real-time messages are notifications of state changes; the database/API remains authoritative.

---

## 7.19 Audit Log

### Purpose
Provide a reliable record of sensitive and operational changes.

### Requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-AUD-001 | Record actor, action, resource, timestamp, and outcome for sensitive actions. | P0 |
| FR-AUD-002 | Record reasons for refunds, voids, discounts, stock adjustments, and shift variances. | P0 |
| FR-AUD-003 | Authorized manager can search audit history. | P1 |
| FR-AUD-004 | Audit entries cannot be edited through normal application workflows. | P0 |
| FR-AUD-005 | Audit data access is itself permission-controlled. | P1 |

Do not log passwords, secrets, full payment credentials, or unnecessary personal data.

---

# 8. End-to-End Business Workflows

## 8.1 Dine-In Order

1. Waiter signs in.
2. Waiter selects an available table.
3. Waiter creates a dine-in order.
4. Waiter adds products, quantities, modifiers, and notes.
5. Backend validates product availability and current pricing.
6. POS Hub creates/commits the order and item records.
7. Order items are routed to Kitchen or Bar.
8. KDS/BDS displays the relevant items.
9. Staff updates preparation status.
10. Waiter sees ready status and serves the customer.
11. Cashier opens the order for settlement.
12. Payment is recorded and verified.
13. Receipt is generated.
14. Eligible inventory and loyalty effects are posted according to configured policy.
15. Reporting reflects the completed transaction.

## 8.2 Takeaway Order

1. Cashier or authorized staff selects Takeaway.
2. Customer association is optional unless policy requires it.
3. Items and modifiers are selected.
4. Order is submitted and routed to stations.
5. Preparation progresses independently from payment.
6. Cashier settles payment.
7. Receipt is issued.
8. Order is handed to customer and completed.

## 8.3 Mixed Kitchen and Bar Order

1. One order contains food and beverages.
2. POS Hub splits item work by station.
3. Kitchen receives food items only.
4. Bar receives beverage items only.
5. Each station tracks its own item statuses.
6. Order-level readiness is calculated from all required items.
7. Waiter is notified when the defined serving condition is met.

## 8.4 Electronic Payment

1. Cashier selects electronic method.
2. Backend creates a payment attempt and unique reference.
3. Provider request is initiated.
4. Payment remains pending until verified.
5. Provider callback or approved confirmation is authenticated and validated.
6. Backend idempotently records the result.
7. Successful payment updates settlement state.
8. Failed or expired payment remains unpaid and is visible for retry/reconciliation.
9. Receipt is issued only according to configured settlement rules.

## 8.5 Inventory Receipt

1. Inventory staff selects supplier or inbound reference.
2. Staff enters received ingredients and quantities.
3. System validates units and quantity.
4. Authorized user confirms receipt.
5. Inventory movements are recorded.
6. Stock balance is updated.
7. Low-stock status is recalculated.
8. Audit record is created.

## 8.6 Recipe-Based Consumption

1. Eligible order item reaches the configured stock-posting trigger.
2. System resolves the recipe version applicable to the item.
3. Ingredient usage is calculated.
4. System validates stock policy.
5. One or more inventory movements are posted with a unique source reference.
6. Duplicate processing is rejected or treated as already applied.
7. Reversal is recorded as a compensating movement if required; historical movement is not erased.

## 8.7 Shift Closing

1. Cashier requests shift close.
2. System calculates expected cash from shift-linked movements.
3. Cashier enters counted cash.
4. System calculates variance.
5. Cashier submits close.
6. Manager approval is requested if variance exceeds configured policy.
7. Shift is locked after finalization.
8. Shift report is available to authorized roles.

---

# 9. Domain Model and Data Requirements

The entities below are logical candidates. They must be mapped to the actual database before any migration is written. Do not create duplicate tables if equivalent entities already exist.

## 9.1 Core Entities

| Domain | Candidate entities | Key relationships |
|---|---|---|
| Identity | users, roles, permissions, user_roles, role_permissions, sessions | User has roles; roles grant permissions |
| Staff | employees, shifts, cash_drawer_movements | Employee may own shifts |
| Customer | customers, members, points_ledger | Customer may have member profile |
| Seating | dining_areas, tables, table_sessions | Table can be linked to active order |
| Catalog | categories, products, modifier_groups, modifier_options, product_station_routes | Product belongs to category and station |
| Ordering | orders, order_items, order_item_modifiers, order_status_history | Order has items and history |
| Preparation | preparation_tickets, preparation_items, preparation_status_history, stations | Items routed to station |
| Payment | payments, payment_attempts, refunds, payment_reconciliations | Payment references order/transaction |
| Receipt | receipts, receipt_delivery_logs | Receipt references settled transaction |
| Inventory | ingredients, units, inventory_movements, stock_balances, stock_counts | Movements affect ingredient balances |
| Recipe | recipes, recipe_versions, recipe_items | Product uses recipe version |
| Supplier | suppliers, purchase_receipts, purchase_receipt_items | Receipt produces stock-in |
| Reporting | report definitions / aggregates where required | Derived from source-of-truth records |
| Audit | audit_logs, outbox_events, inbox_events if applicable | Cross-domain traceability |

## 9.2 Data Integrity

- Primary keys must be stable and unique.
- Foreign keys must protect relationships where supported.
- Financial amounts use exact decimal or integer minor units, never floating-point arithmetic.
- Quantities use appropriate decimal precision.
- Timestamps are stored consistently (prefer UTC) and rendered in configured business timezone.
- Important records include created/updated actor and timestamp.
- Historical transaction price, discount, tax, and product label are snapshotted.
- State transitions are validated.
- Unique constraints protect idempotency and business identifiers.
- Soft deletion/deactivation is preferred for referenced master data.

## 9.3 Data Retention and Privacy

Retention periods must be set by the business and applicable law. Provide:
- Data minimization
- Access control
- Secure backups
- Controlled export
- Retention and deletion policy
- Audit trail for sensitive access where required

---

# 10. API and Integration Requirements

The endpoint list must be derived from the actual backend routes. The following are logical API groups, not claims that these endpoints already exist.

| API group | Typical operations |
|---|---|
| Auth | sign-in, sign-out, session, password reset |
| Users/Roles | user CRUD, role assignment, permission management |
| Customers | search, create, update, history |
| Tables | list, status, assign, transfer |
| Catalog | categories, products, modifiers, availability |
| Orders | create, add item, submit, cancel, detail, history |
| POS Hub | command orchestration, transaction status |
| Kitchen | queue, accept, start, ready, issue |
| Bar | queue, accept, start, ready, issue |
| Payments | create attempt, confirm, callback, refund, reconcile |
| Shifts | open, cash movement, close, variance review |
| Receipts | generate, view, reprint, resend |
| Inventory | ingredients, movements, balances, stock count |
| Recipes | recipe CRUD, versions, costing |
| Members | registration, balance, ledger, redeem |
| Reports | sales, product, payment, shift, inventory |
| Audit | search and detail |
| Realtime | authorized event subscription |

## 10.1 API Standards

- Version APIs where compatibility requires it.
- Validate all inputs server-side.
- Use consistent error envelope and error codes.
- Enforce authorization on every protected operation.
- Support pagination, filtering, and sorting for collection endpoints.
- Use idempotency keys for non-repeatable commands.
- Avoid returning internal stack traces or secrets.
- Document request/response schemas and status codes.
- Apply rate limits to authentication and sensitive endpoints.
- Use correlation IDs to trace requests across services.

## 10.2 External Integrations

Potential integrations:
- QRIS/payment provider
- Card terminal/provider
- Receipt printer
- Email/SMS/WhatsApp notification provider
- Accounting/export system

Each integration requires provider selection, credentials handling, sandbox/production separation, callback verification, timeout/retry policy, reconciliation, and operational ownership. Do not represent an integration as live until verified end-to-end.

---

# 11. Non-Functional Requirements

| ID | Category | Requirement |
|---|---|---|
| NFR-001 | Performance | Common interactive operations should meet an agreed response-time target under measured expected load. |
| NFR-002 | Performance | Large reports must use pagination, aggregation, or background processing where needed. |
| NFR-003 | Reliability | A failed client request must not cause duplicate financial or inventory effects on retry. |
| NFR-004 | Consistency | Financial and stock records must preserve referential and business integrity. |
| NFR-005 | Availability | Define business-hour availability target and maintenance window with stakeholders. |
| NFR-006 | Recovery | Define RPO and RTO and test backup restoration. |
| NFR-007 | Scalability | Architecture must support growth in products, orders, users, and outlets without avoidable redesign. |
| NFR-008 | Accessibility | Core workflows must support keyboard use, visible focus, labels, and sufficient contrast. |
| NFR-009 | Compatibility | Support agreed modern browsers and target screen sizes. |
| NFR-010 | Maintainability | Modules, components, APIs, and business rules must be documented and tested. |
| NFR-011 | Observability | Provide structured logs, metrics, health checks, and actionable alerts. |
| NFR-012 | Security | Encrypt traffic and protect secrets and personal/financial information. |
| NFR-013 | Localization | Support Bahasa Indonesia, configured timezone, currency, and number/date formatting. |
| NFR-014 | Usability | High-frequency POS tasks should minimize unnecessary navigation and input. |

Numerical performance, availability, RPO, and RTO targets must be agreed after expected workload and infrastructure are known.

---

# 12. Security Requirements

| ID | Requirement |
|---|---|
| SEC-001 | Enforce TLS for network traffic outside trusted local boundaries. |
| SEC-002 | Store passwords using a modern password hashing algorithm and safe parameters. |
| SEC-003 | Keep secrets outside source control. |
| SEC-004 | Enforce backend RBAC/permission checks. |
| SEC-005 | Validate and normalize user input. |
| SEC-006 | Use parameterized database queries. |
| SEC-007 | Protect against XSS, CSRF where applicable, and session fixation. |
| SEC-008 | Apply rate limits and abuse controls to authentication and sensitive endpoints. |
| SEC-009 | Verify payment webhooks and provider signatures. |
| SEC-010 | Do not store raw card credentials unless a compliant provider architecture explicitly requires it; prefer tokenization. |
| SEC-011 | Audit refunds, discounts, voids, permission changes, and stock adjustments. |
| SEC-012 | Restrict exports and customer information by role and scope. |
| SEC-013 | Apply secure backup storage and restore access controls. |
| SEC-014 | Keep dependencies patched and scan for known vulnerabilities. |
| SEC-015 | Fail safely when authorization, payment verification, or critical integrity checks fail. |

---

# 13. Error Handling and Recovery

## 13.1 User-Facing States

Every major workflow should define:
- Loading
- Empty
- Validation error
- Permission denied
- Network unavailable
- Server error
- Conflict / stale data
- Success
- Pending external provider

## 13.2 Recovery Rules

- Preserve unsaved user input where safe.
- Do not automatically repeat non-idempotent actions without an idempotency key.
- Display a clear transaction reference for support.
- Allow authorized staff to inspect pending/failed payment attempts.
- Provide retry mechanisms for recoverable integration failures.
- Record technical details in logs, not in customer-facing messages.
- Do not mark a payment, order, or stock effect successful merely because a UI request timed out.

---

# 14. UI/UX Requirements

## 14.1 General Design

- Clear, calm, professional visual hierarchy.
- Consistent spacing, typography, color tokens, and component states.
- High contrast for order and preparation status.
- Touch-friendly controls on tablet.
- Responsive behavior for desktop, laptop, and tablet.
- Confirm destructive or financially sensitive actions.
- Use concise labels familiar to restaurant staff.
- Provide empty, loading, error, and offline/connection states.

## 14.2 POS Screen

Recommended regions:
- Product categories
- Product search/catalog
- Selected table/order context
- Cart/order lines
- Quantity and modifier controls
- Notes
- Subtotal/discount/tax/total summary
- Submit / send-to-station action
- Permission-gated cancellation and discount actions

## 14.3 Kitchen and Bar Screens

- Large readable order cards.
- Clear elapsed time.
- Distinct queued, preparing, ready, and cancelled states.
- Station-specific item visibility.
- Minimal interactions suitable for busy staff.
- Sound/visual notification preferences if supported.
- Reconnection indicator and last update timestamp.

## 14.4 Accessibility

- Semantic controls and labels.
- Keyboard focus visibility.
- Color is not the only status indicator.
- Screen reader names for icon-only controls.
- Error messages associated with their fields.

---

# 15. Testing and Quality Strategy

## 15.1 Unit Testing

Test:
- Price and total calculations
- Discount and tax rules
- Order state transition rules
- Payment state transition rules
- Permission checks
- Recipe consumption calculations
- Unit conversions
- Points earning and redemption
- Idempotency logic
- Cash reconciliation formula

## 15.2 Integration Testing

Test:
- Order to POS Hub
- POS Hub to Kitchen
- POS Hub to Bar
- Payment provider callback to payment state
- Payment to receipt
- Order/recipe to inventory movement
- Sale to membership ledger
- Transaction data to reports
- Authentication and RBAC across API routes

## 15.3 End-to-End Scenarios

| ID | Scenario | Expected result |
|---|---|---|
| TEST-001 | Waiter creates dine-in order | Order is saved with correct table and actor |
| TEST-002 | Order contains food and beverage | Items route to Kitchen and Bar correctly |
| TEST-003 | Kitchen marks food ready | Food status updates and is visible to permitted clients |
| TEST-004 | Bar marks beverage ready | Beverage status updates independently |
| TEST-005 | Cash payment | Payment succeeds and change is correct |
| TEST-006 | Electronic payment fails | Order remains unpaid |
| TEST-007 | Duplicate payment callback | Only one payment effect is recorded |
| TEST-008 | Eligible sale consumes recipe | Correct stock movements are posted once |
| TEST-009 | Order cancellation | Correct cancellation and compensating stock policy is applied |
| TEST-010 | Shift close | Expected cash and variance are calculated |
| TEST-011 | Refund | Refund is permission-checked and auditable |
| TEST-012 | Unauthorized API call | Backend rejects the request |
| TEST-013 | Realtime disconnect/reconnect | Client reloads authoritative current state |
| TEST-014 | Report reconciliation | Totals match source transaction/payment records |

## 15.4 Release Gates

A release cannot be declared production-ready solely because the UI renders or the build passes. Required gates:
- Critical business workflow tests pass.
- Authorization tests pass.
- Financial and inventory integrity tests pass.
- Backup restore is demonstrated.
- Monitoring and alerting are configured.
- Known critical/high vulnerabilities are resolved or formally accepted.
- No unverified mock/stub behavior is presented as production integration.

---

# 16. Deployment, Operations, and Monitoring

## 16.1 Environments

- Development
- Test / QA
- Staging
- Production

Environment credentials and data must be isolated. Production customer/payment data must not be copied to development without an approved anonymization process.

## 16.2 Deployment Requirements

- Reproducible build.
- Versioned database migrations.
- Rollback or forward-fix strategy.
- Health and readiness checks.
- Secure secret injection.
- Persistent database storage.
- Backup schedule.
- Deployment audit trail.

## 16.3 Monitoring

Monitor:
- API availability and latency
- Database health and connection saturation
- Payment callback failures
- Order submission and routing failures
- Kitchen/Bar event lag
- Inventory posting failures
- Background job failures
- Disk and memory utilization
- Backup completion and restore test status

Alert on actionable failures, not merely noisy transient events.

---

# 17. Implementation Roadmap

Roadmap order is provisional and must be adjusted based on repository audit and dependencies.

| Phase | Scope | Exit criteria |
|---|---|---|
| 0 — Discovery | Repository audit, stakeholder validation, current architecture map | Existing vs missing scope documented |
| 1 — Foundation | Auth, roles, design system, data model, audit baseline | Secure login and permission checks tested |
| 2 — Catalog & Seating | Categories, products, modifiers, stations, tables | Valid menu and table setup |
| 3 — Core POS | Order creation, POS Hub, item routing, order lifecycle | End-to-end order reaches correct stations |
| 4 — Preparation | Kitchen and Bar screens, real-time status | Station workflows pass E2E |
| 5 — Payments & Receipts | Cash, approved electronic provider, shift, receipts | Settlement and reconciliation pass |
| 6 — Inventory | Ingredients, recipes, movements, stock count | Idempotent stock posting and traceability pass |
| 7 — Loyalty & Reports | Members, points ledger, dashboard, reports | Reports reconcile to source data |
| 8 — Production Readiness | Security, performance, recovery, monitoring, training | Release gates satisfied |

---

# 18. Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Existing folder structure differs from proposed structure | Unnecessary refactor or broken imports | Audit and map before changing |
| Duplicate order/payment submissions | Financial inconsistency | Idempotency keys and unique constraints |
| Duplicate inventory deduction | Incorrect stock | Unique source references and transactional posting |
| Payment provider callback spoofing | False paid status | Signature verification and server-side validation |
| Kitchen/Bar event delay | Service disruption | Retry, observability, state resync |
| Recipe changes alter historical calculations | Incorrect reports | Versioned recipes and transaction snapshots |
| Unclear tax/service policy | Incorrect receipts and sales totals | Stakeholder sign-off before implementation |
| Single outlet assumptions | Costly future changes | Confirm outlet scope and model boundaries |
| Uncontrolled access | Data exposure or fraud | Least privilege and audit |
| Unverified integrations | Failed production operations | Provider-specific integration test and go-live checklist |

---

# 19. Open Questions Requiring Product Owner Decisions

Do not silently decide these items during implementation:

1. Is the first release single-outlet or multi-outlet?
2. What is the official business-day cutoff and timezone?
3. Which taxes and service charges apply, and how are they calculated?
4. Which QRIS/payment provider and card terminal are used?
5. Is split payment required in MVP?
6. Can customers pay before or after preparation?
7. At what event should recipe stock consumption be posted?
8. Is negative stock blocked, warned, or allowed with approval?
9. Are discounts restricted by role or amount threshold?
10. What approval is required for voids and refunds?
11. Are reservations required?
12. Is delivery required in the first release?
13. Which receipt printer models and paper sizes must be supported?
14. What are the retention requirements for customer and transaction data?
15. What are expected concurrent users, daily orders, and peak throughput?
16. What are the agreed availability, RPO, and RTO targets?
17. Are tips, service charge, and cashier paid-outs tracked?
18. What is the loyalty points earning, redemption, and expiry policy?

---

# 20. Acceptance Criteria — Product Level

The product can be considered ready for controlled production rollout only when:

- A user can authenticate and only access authorized functions.
- Menu and table configuration can be maintained by authorized roles.
- A waiter can create and submit an order.
- POS Hub routes food and beverage items to the correct stations.
- Kitchen and Bar can update their own preparation items.
- Cashier can settle supported payment methods using verified outcomes.
- Receipt generation and reprint are traceable.
- Shift cash reconciliation is accurate according to approved rules.
- Inventory movements are traceable and duplicate-safe.
- Recipe versions preserve historical calculation context.
- Membership points are ledger-based and idempotent.
- Dashboard and reports reconcile to source transactions.
- Critical workflows have automated tests.
- Monitoring, backups, and restore procedures are verified.
- No critical security issue remains unresolved without formal risk acceptance.
- All production integrations are verified against real provider contracts and credentials.

---

# 21. Repository Audit and Implementation Guardrails

This section is mandatory for the coding agent (Antigravity or equivalent).

## 21.1 Audit Before Editing

Before creating or modifying files:

1. Identify repository root and active branch.
2. Inspect the full directory tree, excluding generated/vendor folders as appropriate.
3. Inspect README, package manifests, lockfiles, build config, environment examples, route definitions, database migrations, tests, and Docker files.
4. Identify actual frontend and backend frameworks.
5. Identify existing Atom, Molecule, Organism, Template, and Page directories.
6. Inspect representative components to verify actual composition—not merely folder naming.
7. Map existing screens and routes to the product modules in this PRD.
8. Map existing API endpoints and database entities.
9. Classify every feature as `EXISTING`, `PARTIAL`, `MISSING`, `PLANNED`, or `NOT VERIFIED`.
10. Record evidence paths and relevant symbols.

## 21.2 Preserve Existing Architecture

- Do not replace a working language or framework without an approved migration decision.
- Do not move or rename folders as part of PRD implementation.
- Do not delete existing files.
- Do not rewrite working business logic.
- Do not create duplicate components, services, routes, or database entities.
- Do not change environment variable names, Docker service names, ports, or deployment contracts without approval.
- Do not install dependencies during a documentation-only task.
- Do not run destructive database migrations.
- Do not introduce mock data as evidence of production readiness.
- Do not invent API endpoints, schema, integrations, or current feature status.

## 21.3 Atomic Design Mapping

If the repository has an existing component structure, document a mapping:

| Atomic level | Existing path | Evidence | Gap / recommendation |
|---|---|---|---|
| Atoms | To be discovered | To be inspected | Pending audit |
| Molecules | To be discovered | To be inspected | Pending audit |
| Organisms | To be discovered | To be inspected | Pending audit |
| Templates | To be discovered | To be inspected | Pending audit |
| Pages | To be discovered | To be inspected | Pending audit |

Do not create the example paths automatically.

## 21.4 Required Audit Outputs

Store audit outputs in the repository's existing documentation location, if one exists:

- Repository architecture inventory
- Atomic Design assessment
- Tech stack assessment
- Existing module/API/database mapping
- Gap analysis
- Risk register

If no suitable documentation directory exists, report the recommended location and request/record approval before creating a new structure.

---

# 22. Requirement Traceability

Each requirement must be traceable through:

`Requirement ID → Module → UI / API → Data entity → Test case → Release phase`

Example:

| Requirement | Module | UI | API / service | Data | Test |
|---|---|---|---|---|---|
| FR-ORDER-006 | Order | POSPage / Submit action | Order submission service | orders, order_items | TEST-001 |
| FR-KDS-001 | Kitchen | KitchenPage | Kitchen queue service | preparation_items | TEST-002 |
| FR-PAY-004 | Payment | Checkout | Payment verification service | payments, payment_attempts | TEST-006/007 |
| FR-INV-010 | Inventory | Inventory movement view | Inventory posting service | inventory_movements | TEST-008 |

The exact file paths and endpoint names are to be filled after repository audit.

---

# 23. Glossary

| Term | Definition |
|---|---|
| POS | Point of Sale; system for recording sales and payments |
| POS Hub | Central application capability coordinating POS workflows |
| KDS | Kitchen Display System |
| BDS | Bar Display System |
| Atomic Design | UI component hierarchy: Atoms, Molecules, Organisms, Templates, Pages |
| Order | Customer request containing one or more items |
| Order Item | Individual product line in an order |
| Payment | Attempt or record of settlement against an order |
| Receipt | Customer-facing proof/summary of a transaction |
| Recipe | Ingredient composition for a menu product |
| Inventory Movement | Auditable event that changes stock |
| Idempotency | Repeating the same command does not create repeated business effects |
| RBAC | Role-Based Access Control |
| Outbox | Durable record used to publish events after database commit |
| Reconciliation | Comparing records from independent sources to identify differences |

---

# 24. Final Product Principles

1. **Evidence Before Assumption** — document current implementation only after inspection.
2. **Reuse Before Create** — reuse existing components, services, and schemas.
3. **Preserve Before Refactor** — do not break working behavior to match a preferred folder diagram.
4. **Backend Is Authoritative** — never trust client-only calculations for money, permission, payment, or stock.
5. **Trace Every Critical Change** — financial, inventory, and permission actions must be auditable.
6. **Idempotent by Design** — retries must not duplicate business effects.
7. **Separate State Machines** — order, preparation, and payment statuses are related but distinct.
8. **Production Evidence** — a feature is not production-ready until its real integration and tests are verified.

**End of PRD**
