/// Represents a single user account within the bank.
#[derive(Debug)]
struct Account {
    id: u32,
    balance: i32,
    holder: String,
}

impl Account {
    /// Instantiates a new Account with a starting balance of zero.
    fn new(id: u32, holder: String) -> Self {
        Account {
            id,
            holder,
            balance: 0,
        }
    }

    /// Generates a formatted string detailing the account holder and current balance.
    /// Generates a formatted string detailing the account ID, holder, and current balance.
    fn summary(&self) -> String {
        format!("[ID: {}] {} has a balance of ${}", self.id, self.holder, self.balance)
    }

    /// Adds a specified amount to the account balance and returns the updated balance.
    fn deposit(&mut self, amount: i32) -> i32 {
        self.balance += amount;
        self.balance
    }

    /// Deducts a specified amount from the account balance and returns the updated balance.
    fn withdraw(&mut self, amount: i32) -> i32 {
        self.balance -= amount;
        self.balance
    }
}

/// Represents a financial institution holding multiple accounts.
#[derive(Debug)]
struct Bank {
    accounts: Vec<Account>,
}

impl Bank {
    /// Initializes a new Bank with an empty ledger of accounts.
    fn new() -> Self {
        Bank { accounts: vec![] }
    }

    /// Takes ownership of an account and adds it to the bank's active ledger.
    fn add_account(&mut self, account: Account) {
        self.accounts.push(account);
    }

    /// Calculates and returns the sum of all account balances within the bank.
    fn total_balance(&self) -> i32 {
        self.accounts
            .iter()
            .map(|account| account.balance)
            .sum()
    }

    /// Compiles a list of summaries for all accounts currently held in the bank.
    fn summary(&self) -> Vec<String> {
        self.accounts
            .iter()
            .map(|account| account.summary())
            .collect::<Vec<String>>()
    }
}

fn main() {
    // Initializes the main bank instance
    let mut bank = Bank::new();
    
    // Creates several new accounts to test the vector logic
    let mut account1 = Account::new(1, String::from("Hugo Azevedo"));
    let mut account2 = Account::new(2, String::from("House Savings Fund"));
    let mut account3 = Account::new(3, String::from("Pedro Relvas"));
    let mut account4 = Account::new(3, String::from("André Job"));
    let mut account5 = Account::new(3, String::from("Luís Rebelo"));

    // Processes initial deposits and withdrawals
    account1.deposit(500);
    account1.withdraw(250);

    account2.deposit(150000); 
    account3.deposit(1200);
    account4.deposit(12000);
    account5.deposit(8000);

    // Prints an individual account summary just to verify the method
    println!("--- Individual Check ---");
    println!("{}", account1.summary());
    println!("------------------------\n");

    // Transfers ownership of the accounts into the bank's vector
    bank.add_account(account1);
    bank.add_account(account2);
    bank.add_account(account3);
    bank.add_account(account4);
    bank.add_account(account5);

    // Displays the overall bank summary array and total operating balance
    println!("Bank Ledger:");
    println!("{:#?}", bank.summary());
    println!("\nTotal Bank Liquidity: ${}", bank.total_balance());
}