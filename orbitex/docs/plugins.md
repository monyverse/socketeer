# orbitex Plugin API v2

orbitex plugins v2 is updated orbitex plugin system. We distribute plugins as orbitex gems.

## Development

1. List your plugins in Gemfile.plugins.

2. Install plugins `bundle install`.

3. Start your plugin development and integration.

## Build

### Using default Dockerfile

Default Dockerfile has two stages. First stage is base image build and second is installation plugins into base image.

Note that building image from scratch takes much more time. If you didn't changes in orbitex code use [Dockerfile.plugin](#using-dockerfileplugin).

* To build base image run `docker build --target base --tag orbitex:base .`

* To build image with plugins from scratch run `docker build --tag orbitex:custom .`

### Using Dockerfile.plugin

You can use built base image and extend it by adding plugins into `Gemfile.plugin`.

1. Copy `Dockerfile.plugin` and `Gemfile.plugin` into empty directory.

2. List yor plugins in `Gemfile.plugin`.

3. Change base image in `Dockerfile.plugin` (default is rubykube/orbitex:latest).

4. Build your custom image `docker build --tag orbitex:custom -f Dockerfile.plugin .`
