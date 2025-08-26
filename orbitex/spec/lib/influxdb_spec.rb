# frozen_string_literal: true

describe orbitex::InfluxDB do
  context 'host sharding' do
    before do
      orbitex::InfluxDB.instance_variable_set(:@clients, {})
      orbitex::InfluxDB.stubs(:config).returns({ host: %w[inflxudb-0 inflxudb-1] })
    end

    after do
      orbitex::InfluxDB.instance_variable_set(:@clients, {})
    end

    it do
      expect(orbitex::InfluxDB.client(keyshard: 'btcusd').config.hosts).to eq(['inflxudb-1'])
      expect(orbitex::InfluxDB.client(keyshard: 'ethusd').config.hosts).to eq(['inflxudb-0'])
    end
  end
end
