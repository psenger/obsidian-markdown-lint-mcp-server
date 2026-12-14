# Connector class hierarchy

Eight connector implementations share a common interface and each uses its own configuration.

1. Locate the shared connector.
3. Locate its settings.
3. Check the read method.

## Connector interface

## Original in Obsidian

```mermaid
classDiagram
  class Connector {
    +connect()
    +disconnect()
  }
  class FileConnector {
    +read()
    +write()
  }
  Connector <|-- FileConnector
  FileConnector --> FileConfig : uses
  class HttpConnector {
    +read()
    +write()
  }
  Connector <|-- HttpConnector
  HttpConnector --> HttpConfig : uses
  class QueueConnector {
    +read()
    +write()
  }
  Connector <|-- QueueConnector
  QueueConnector --> QueueConfig : uses
  class DatabaseConnector {
    +read()
    +write()
  }
  Connector <|-- DatabaseConnector
  DatabaseConnector --> DatabaseConfig : uses
  class ObjectStoreConnector {
    +read()
    +write()
  }
  Connector <|-- ObjectStoreConnector
  ObjectStoreConnector --> ObjectStoreConfig : uses
  class StreamConnector {
    +read()
    +write()
  }
  Connector <|-- StreamConnector
  StreamConnector --> StreamConfig : uses
  class CacheConnector {
    +read()
    +write()
  }
  Connector <|-- CacheConnector
  CacheConnector --> CacheConfig : uses
  class ArchiveConnector {
    +read()
    +write()
  }
  Connector <|-- ArchiveConnector
  ArchiveConnector --> ArchiveConfig : uses
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)
