# .desktop

install_data(
  ('@0@.desktop').format(application_id),
  install_dir: get_option('prefix') / 'share/applications'
)


# .metainfo.xml

install_data(
  ('@0@.metainfo.xml').format(application_id),
  install_dir: get_option('datadir') / 'metainfo'
)


# .gschema.xml

install_data(
  ('@0@.gschema.xml').format(application_id),
  install_dir: get_option('datadir') / 'glib-2.0/schemas'
)

# .service

configure_file(
  input: '@0@.service.in'.format(application_id),
  output: '@0@.service'.format(application_id),
  configuration: {'bindir': get_option('prefix') / get_option('bindir')},
  install_dir: get_option('datadir') / 'dbus-1/services',
)
