package ch.frankel.blog;

import tools.jackson.core.JsonGenerator;
import tools.jackson.databind.SerializationContext;
import tools.jackson.databind.ser.std.StdSerializer;

public class StockLevelSerializer extends StdSerializer<StockLevel> {

    protected StockLevelSerializer() {
        super(StockLevel.class);
    }

    @Override
    public void serialize(StockLevel stockLevel, JsonGenerator generator, SerializationContext context) {
        generator.writeStartObject();
        generator.writeNumberProperty("product_id", stockLevel.getId().getProductId());
        generator.writeNumberProperty("quantity", stockLevel.getQuantity());
        generator.writePOJOProperty("warehouse", stockLevel.getWarehouse());
        generator.writeEndObject();
    }
}
