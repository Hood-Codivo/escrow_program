use anchor_lang::system_program;
use anchor_lang::prelude::*; // This line imports the necessary modules and traits from the Anchor framework, which is used for developing Solana programs. It provides various utilities and macros to simplify the development process.


declare_id!("4FFGz1p88s6vCLdypbqpQbYEAUx97nvjn35yZCt4ouEz");

#[program] // This module defines the program's instructions and their corresponding handlers.
pub mod account_ownership {  // The `initialize` function is the entry point for the program's initialization process. It takes a context object that contains the accounts involved in the transaction and returns a result indicating success or failure.
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, amount: u64) -> Result<()> {   // This function initializes an escrow account with the seller's public key and the amount to be paid.
        let escrow = &mut ctx.accounts.escrow; // A mutable reference to the `escrow` account is obtained from the context, allowing the function to modify its data.
        
        escrow.seller = ctx.accounts.user.key(); // The `seller` field of the `escrow` account is set to the public key of the user who is initializing the escrow. This indicates that the user is the seller in this transaction.
        escrow.amount = amount; // The `amount` field of the `escrow` account is set to the value passed as an argument to the function, representing the amount that the buyer will need to pay to complete the transaction.   
        escrow.bump = ctx.bumps.escrow; // The `bump` field of the `escrow` account is set to the bump seed obtained from the context. This bump seed is used to generate a program-derived address (PDA) for the `escrow` account, ensuring that it has a unique and valid address on the Solana blockchain.
        

        // Transfer sol into the escrow account
        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(), // The `system_program` account is obtained from the context and converted to an account info object. This account is required for performing system-level operations, such as transferring lamports (the native currency of Solana) between accounts.
            system_program::Transfer {
                from: ctx.accounts.user.to_account_info(), // The `from` field specifies the account from which the lamports will be transferred. In this case, it is the user's account.
                to: ctx.accounts.escrow.to_account_info(), // The `to` field specifies the account to which the lamports will be transferred. In this case, it is the escrow account.
            },

        );

        system_program::transfer(cpi_context, amount)?; // 

        Ok(())
    }

    pub fn accept(ctx: Context<Accept>) -> Result<()> {
        {
            let escrow = &mut ctx.accounts.escrow; // A mutable reference to the `escrow` account is obtained from the context, allowing the function to modify its data.

            // set buyer
            escrow.buyer = ctx.accounts.buyer.key(); // The `buyer` field of the `escrow` account is set to the public key of the `buyer` account.
        }

        let amount = ctx.accounts.escrow.amount; // The `amount` variable is assigned the value of the `amount` field from the `escrow` account, representing the amount that the buyer will need to pay to complete the transaction.
        let seller = ctx.accounts.escrow.seller;
        let bump = ctx.accounts.escrow.bump;

        // seeds for PDA signing
        let seeds = &[
            b"escrow", // A static string "escrow" is included  as part of the seeds used to derive the program-derived address (PDA) for the `escrow` account. This helps ensure that the correct account is accessed during the transaction.
            seller.as_ref(), // The public key of the seller is included as part of the seeds used to derive the PDA for the `escrow` account. This ensures that the correct account is accessed based on the seller's public key.
            &[bump], // The bump seed is included as part of the seeds used to derive the PDA for the `escrow` account. This helps ensure that the correct account is accessed based on the bump seed that was used during the initialization of the account.
        ];

        let signer = &[&seeds[..]]; // The `signer` variable is assigned a reference to the seeds array, which will be used for signing the transaction when transferring lamports from the escrow account to the seller's account.



        // transfer SOL from escrow to buyer
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),  // The `system_program` account is obtained from the context and converted to an account info object. This account is required for performing system-level operations, such as transferring lamports (the native currency of Solana) between accounts.
            system_program::Transfer {
                from: ctx.accounts.escrow.to_account_info(),  // The `from` field specifies the account from which the lamports will be transferred. In this case, it is the escrow account.
                to: ctx.accounts.buyer.to_account_info(), // The `to` field specifies the account to which the lamports will be transferred. In this case, it is the buyer's account.
            },
            signer, // The `signer` variable is passed as an argument to the `new_with_signer` function, indicating that the transaction will be signed using the seeds provided in the `signer` variable. This ensures that the correct account is authorized to perform the transfer of lamports from the escrow account to the buyer's account.
        );

        system_program::transfer(cpi_context, amount)?; // The `transfer` function from the `system_program` module is called with the constructed context and the amount to be transferred. This function will execute the transfer of lamports from the escrow account to the buyer's account, completing the transaction.

        Ok(())
    }

    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        let escrow = &ctx.accounts.escrow; // A reference to the `escrow` account is obtained from the context, allowing the function to access its data.

        require!(
            escrow.seller == ctx.accounts.seller.key(), // The `require!` macro is used to check if the `seller` field of the `escrow` account matches the public key of the `seller` account provided in the context. This ensures that only the seller who initialized the escrow can cancel it. If this condition is not met, an error will be returned, preventing unauthorized cancellation of the escrow.
            CustomError::UnauthorizedSeller // If the condition in the `require!` macro is not met, a custom error of type `UnauthorizedSeller` will be returned. This error indicates that the seller attempting to cancel the escrow is not authorized to do so, providing a clear message about the reason for the failure of the cancellation attempt.
        );

        // PDA signer seeds
        let seeds = &[
            b"escrow",  // A static string "escrow" is included as part of the seeds used to derive the program-derived address (PDA) for the `escrow` account. This helps ensure that the correct account is accessed during the transaction.
            escrow.seller.as_ref(), // The public key of the seller is included as part of the seeds used to derive the PDA for the `escrow` account. This ensures that the correct
            &[escrow.bump], // The bump seed is included as part of the seeds used to derive the PDA for the `escrow` account. This helps ensure that the correct account is accessed based on the bump seed that was used during the initialization of the account.
        ];
        let signer = &[&seeds[..]]; // The `signer` variable is assigned a reference to the seeds array, which will be used for signing the transaction when transferring lamports from the escrow account back to the seller's account.

        // refund seller
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(), // The `system_program` account is obtained from the context and converted to an account info object. This account is required for performing system-level operations, such as transferring lamports (the native currency of Solana) between accounts.
            system_program::Transfer {
                from: ctx.accounts.escrow.to_account_info(), // The `from` field specifies the account from which the lamports will be transferred. In this case, it is the escrow account.
                to: ctx.accounts.seller.to_account_info(), // The `to` field specifies the account to which the lamports will be transferred. In this case, it is the seller's account.
            },
            signer, // The `signer` variable is passed as an argument to the `new_with_signer` function, indicating that the transaction will be signed using the seeds provided in the `signer` variable. This ensures that the correct account is authorized to perform the transfer of lamports from the escrow account back to the seller's account.
        );
        system_program::transfer(cpi_context, escrow.amount)?; // The `transfer` function is called with the `cpi_context` and the amount of lamports to be transferred. This performs the actual transfer of lamports from the escrow account back to the seller's account.

        Ok(())
    }

  

}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init, // The `init` attribute indicates that the `escrow` account will be created during the transaction. This means that when the `initialize` function is called, a new account will be allocated on the Solana blockchain to store the escrow data.
        seeds = [b"escrow", user.key().as_ref()], // The `seeds` attribute is used to derive a unique address for the `escrow` account based on a combination of a static string ("escrow") and the public key of the user. This ensures that each user can have their own escrow account without conflicts.
        bump, // The `bump` attribute is used to find a valid program-derived address (PDA) for the `escrow` account. It allows the program to generate a unique address that can be used to store the escrow data securely on the Solana blockchain.
        payer = user, // The `payer` attribute specifies that the `user` account will be responsible for paying the rent for the new `escrow` account. This means that when the `escrow` account is created, the necessary lamports will be deducted from the user's account to cover the rent for storing the escrow data on the blockchain.
        space = 8 + 32 + 32 + 8 + 1  // The `space` attribute specifies the amount of space (in bytes) that will be allocated for the `escrow` account's data. In this case, it includes 8 bytes for the account discriminator, 32 bytes for the seller's public key, 32 bytes for the buyer's public key, 8 bytes for the amount, and 1 byte for the bump, totaling 81 bytes.

    )]
    pub escrow: Account<'info, Escrow>, // The `escrow` account is initialized with the `init` attribute, which indicates that it will be created during the transaction. The `payer` attribute specifies that the `user` account will be responsible for paying the rent for the new account. The `space` attribute defines the amount of space (in bytes) that will be allocated for the account's data, which includes an 8-byte discriminator, a 32-byte public key for the seller, a 32-byte public key for the buyer, an 8-byte unsigned integer for the amount, and a 1-byte bump.

    #[account(mut)] // The `user` account is marked as mutable, indicating that it can be modified during the transaction. This is necessary because the user will be paying for the creation of the `escrow` account, which may involve transferring lamports from the user's account to cover the rent for the new account. By marking it as mutable, the program allows for these changes to be made to the user's account during the transaction.
    pub user: Signer<'info>,  // The `user` account is marked as mutable, indicating that it can be modified during the transaction. It is also a signer, meaning that the user must sign the transaction to authorize it.

    pub system_program: Program<'info, System>, // The `system_program` account is required for creating new accounts and transferring lamports. It is included in the context to allow the program to perform these operations as part of the transaction.
}

#[derive(Accounts)]
pub struct Accept<'info> {
    #[account(
        mut, // The `escrow` account is marked as mutable, indicating that it can be modified during the transaction. This is necessary because the `accept` function will update the `buyer` field of the `escrow` account to reflect the buyer's public key when they accept the escrow.
        close = seller, // The `close` attribute indicates that the `escrow` account will be closed at the end of the transaction, and any remaining lamports in the account will be transferred to the `seller` account. This is done to clean up the account after the escrow transaction is completed, ensuring that there are no unnecessary accounts left on the blockchain.
        seeds = [b"escrow", escrow.seller.as_ref()], // The `seeds` attribute is used to derive the address of the `escrow` account based on a combination of a static string ("escrow") and the public key of the seller. This ensures that the correct `escrow` account is accessed when the buyer accepts the escrow.
        bump = escrow.bump, // The `bump` attribute is used to find the valid program-derived address (PDA) for the `escrow` account. It ensures that the correct `escrow` account is accessed based on the bump seed that was used during the initialization of the account.
    )]
    pub escrow: Account<'info, Escrow>, // The `escrow` account is marked as mutable, indicating that it can be modified during the transaction. It is accessed using the `seeds` and `bump` attributes to ensure that the correct account is accessed based on the seller's public key and the bump seed.

    #[account(mut)] // The `buyer` account is marked as mutable, indicating that it can be modified during the transaction. This is necessary because the buyer will be accepting the escrow, which may involve transferring lamports or updating the buyer's account information. By marking it as mutable, the program allows for these changes to be made to the buyer's account during the transaction.
    pub buyer: Signer<'info>, // The `buyer` account is marked as mutable, indicating that it can be modified during the transaction. It is also a signer, meaning that the buyer must sign the transaction to authorize it.

    #[account(mut, address = escrow.seller)]
    pub seller: SystemAccount<'info>,

    pub system_program: Program<'info, System>, // The `system_program` account is required for transferring lamports from the escrow account to the buyer's account when the buyer accepts the escrow. It is included in the context to allow the program to perform this operation as part of the transaction.
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(
        mut, // The `escrow` account is marked as mutable, indicating that it can be modified during the transaction. This is necessary because the `cancel` function will update the `escrow` account to reflect the cancellation of the escrow, which may involve transferring lamports back to the seller or updating the account's state.
        close = seller, // The `close` attribute indicates that the `escrow` account will be closed after the transaction is completed. When the `escrow` account is closed, any remaining lamports in the account will be transferred back to the `seller` account specified in the `close` attribute. This ensures that any unused funds in the escrow account are returned to the seller when the escrow is canceled or completed.
        seeds = [b"escrow", escrow.seller.as_ref()], // The `seeds` attribute is used to derive the address of the `escrow` account based on a combination of a static string ("escrow") and the public key of the seller. This ensures that the correct `escrow` account is accessed when the seller cancels the escrow.
        bump = escrow.bump, // The `bump` attribute is used to find the valid program-derived address (PDA) for the `escrow` account. It ensures that the correct `escrow` account is accessed based on the bump seed that was used during the initialization of the account.
    )]
    pub escrow: Account<'info, Escrow>, // The `escrow` account is marked as mutable, indicating that it can be modified during the transaction. It is accessed using the `seeds` and `bump` attributes to ensure that the correct account is accessed based on the seller's public key and the bump seed.

    #[account(mut)] // The `seller` account is marked as mutable, indicating that it can be modified during the transaction. This is necessary because the seller will be receiving lamports back from the escrow when they cancel it.
    pub seller: Signer<'info>, // The `seller` account is marked as mutable, indicating that it can be modified during the transaction. It is also a signer, meaning that the seller must sign the transaction to authorize it.

    pub system_program: Program<'info, System>, // The `system_program` account is required for transferring lamports from the escrow account back to the seller's account when the seller cancels the escrow. It is included in the context to allow the program to perform this operation as part of the transaction.
}

#[error_code] // This module defines custom error codes for the program. In this case, it includes an error code for unauthorized sellers who attempt to cancel an escrow that they did not initialize.
pub enum CustomError {
    #[msg("Unauthorized seller")] // The `msg` attribute provides a human-readable message for the `UnauthorizedSeller` error code. This message will be displayed when this error is encountered, providing clarity about the reason for the error.
    UnauthorizedSeller, // The `UnauthorizedSeller` variant represents an error that occurs when a seller attempts to cancel an escrow that they did not initialize. This error is used to prevent unauthorized cancellation of escrows and to ensure that only the original seller can cancel their own escrow.
}


#[account] // The `Escrow` struct defines the data structure for the `escrow` account. It includes fields for the seller's public key, the buyer's public key, the amount to be paid, and a bump seed for generating a program-derived address (PDA). This struct will be used to store the relevant information about the escrow transaction on the Solana blockchain.
pub struct Escrow {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub amount: u64,
    pub bump: u8,
}