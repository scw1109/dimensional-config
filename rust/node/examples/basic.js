const { DimensionalConfig } = require('..');
const config = DimensionalConfig.fromString(`
dimensions { dimension-keys = [environment], available-dimensions { environment = [dev, prod] } }
service { name = example, replicas = 1 }
"dimension:environment=prod" { service.replicas = 3 }
`);
const selector = config.selector();
selector.set('environment', 'prod');
console.log(selector.getConfig().toObject());
