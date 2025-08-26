# frozen_string_literal: true

class FakeBlockchain < orbitex::Blockchain::Abstract
  def initialize
    @features = { cash_addr_format: false, case_sensitive: true }
  end

  def configure(settings = {}); end
end

class FakeWallet < orbitex::Wallet::Abstract
  def initialize(features = {})
    @features = features
  end

  def configure(settings = {}); end
end

orbitex::Blockchain.registry[:fake] = FakeBlockchain
orbitex::Wallet.registry[:fake] = FakeWallet
