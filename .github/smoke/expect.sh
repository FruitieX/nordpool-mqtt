# Prices come from Nord Pool's API, so the smoke test only requires the MQTT
# connection to keep CI independent of that service.
EXPECT='New client connected from .* as nordpool-mqtt'
